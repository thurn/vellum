//! The checks upkeep switched off for a train reach its verifiers, which leave them out of the
//! train's listing even after a landing on `staging` switches them back on.

use super::*;
use crate::hub::open_in_memory;
use crate::hub::train::switch_offs::{self, SwitchOff};
use ignite_core::ids::CheckName;

fn switch_off(tx: &Transaction<'_>, pin: &Pin, check: &str) {
    switch_offs::record(
        tx,
        &SwitchOff {
            check: check.parse().unwrap(),
            result: ResultKey {
                check: check.parse().unwrap(),
                hash: "ab".repeat(32).parse().unwrap(),
                platform: None,
            },
            pin: pin.clone(),
            ticket: Some("AY46X".parse().unwrap()),
            reason: "The repair window ended.".into(),
            at: NOW,
        },
    )
    .unwrap();
}

#[test]
fn a_verify_claim_names_each_check_switched_off_for_the_train_once() {
    let mut conn = open_in_memory().unwrap();
    let pin = start(&mut conn);
    let tx = conn
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .unwrap();
    // Upkeep switched `unit:one` off twice, because a staging landing switched it on between.
    for check in ["unit:one", "unit:two", "unit:one"] {
        switch_off(&tx, &pin, check);
    }
    tx.commit().unwrap();

    let reply = send(
        &mut conn,
        &linux(),
        Action::Claim {
            pin: pin.clone(),
            operation: Operation::Verify(Os::Linux),
        },
        NOW,
    )
    .unwrap();

    let names: Vec<_> = reply.switched_off.iter().map(CheckName::as_str).collect();
    assert_eq!(names, ["unit:one", "unit:two"]);
}

/// A repair's witnesses name the failing checks it displaced. When upkeep switches one off, every
/// later listing leaves it out, so the hub must not refuse the evidence for lacking it.
#[test]
fn a_witness_switched_off_for_the_train_does_not_hold_promotion() {
    let mut conn = open_in_memory().unwrap();
    setup(&conn);
    let switched: CheckName = "unit:switched".parse().unwrap();
    super::super::super::accept_catches(&conn, &sha("bbbb"), &[switched], NOW).unwrap();
    let train = send(&mut conn, &linux(), poll(Os::Linux, "aaaa", &["bbbb"]), NOW).unwrap();
    let pin = train.status.active.unwrap().pin;
    let cut = intent(&mut conn, &pin, Operation::Cut, None, "bbbb", NOW);
    send(&mut conn, &linux(), observe(&cut), NOW).unwrap();
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(Os::Linux), NOW);
    let linux_pass = report(&conn, &lease, Os::Linux, true);
    send(&mut conn, &linux(), linux_pass, NOW).unwrap();
    let lease = claim(&mut conn, &mac(), &pin, Operation::Verify(Os::Macos), NOW);
    let tx = conn
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .unwrap();
    switch_off(&tx, &pin, "unit:switched");
    tx.commit().unwrap();

    let mac_pass = report(&conn, &lease, Os::Macos, true);
    let train = send(&mut conn, &mac(), mac_pass, NOW).unwrap();

    assert_eq!(train.status.active.unwrap().phase, Phase::Promoting);
}

/// A check switched off by hand while a train lists it leaves the train's next listings, like
/// one upkeep switched off. A check the train never listed gets no record.
#[test]
fn a_check_switched_off_by_hand_that_the_train_lists_is_switched_off_for_the_train() {
    let mut conn = open_in_memory().unwrap();
    let pin = start(&mut conn);
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(Os::Linux), NOW);
    let failure = report(&conn, &lease, Os::Linux, false);
    send(&mut conn, &linux(), failure, NOW).unwrap();
    let tx = conn
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .unwrap();
    let listed: CheckName = "unit:check".parse().unwrap();
    let unlisted: CheckName = "unit:elsewhere".parse().unwrap();
    assert!(switch_offs::by_hand(&tx, &listed, None, "flaky", NOW).unwrap());
    assert!(!switch_offs::by_hand(&tx, &unlisted, None, "flaky", NOW).unwrap());
    assert!(
        !switch_offs::by_hand(&tx, &listed, None, "again", NOW).unwrap(),
        "recorded once"
    );
    tx.commit().unwrap();

    let entries = switch_offs::entries(&conn, pin.train).unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].result.check, listed);
    assert_eq!(entries[0].result.platform, Some(Os::Linux));
    assert_eq!(entries[0].ticket, None);
    let reply = send(
        &mut conn,
        &mac(),
        Action::Claim {
            pin: pin.clone(),
            operation: Operation::Verify(Os::Macos),
        },
        NOW,
    )
    .unwrap();
    assert_eq!(reply.switched_off, [listed]);
}

/// Past the deadline the verifier forces only builds, protected, edited and failing checks, and
/// sends a witness with the deferred checks. Before the deadline a deferred witness still holds
/// the train: the hub keeps the evidence, but does not promote.
#[test]
fn past_the_deadline_a_deferred_witness_does_not_hold_promotion() {
    let later = NOW.plus_seconds(120.0);
    for (at, promotes) in [(NOW, false), (later, true)] {
        let mut conn = open_in_memory().unwrap();
        setup(&conn);
        let mut policy = policy(&conn).unwrap().unwrap();
        policy.train.as_mut().unwrap().deadline_minutes = 1;
        publish(&conn, &policy).unwrap();
        let deferred: CheckName = "unit:deferred".parse().unwrap();
        super::super::super::accept_catches(
            &conn,
            &sha("bbbb"),
            std::slice::from_ref(&deferred),
            NOW,
        )
        .unwrap();
        let train = send(&mut conn, &linux(), poll(Os::Linux, "aaaa", &["bbbb"]), NOW).unwrap();
        let pin = train.status.active.unwrap().pin;
        let cut = intent(&mut conn, &pin, Operation::Cut, None, "bbbb", NOW);
        send(&mut conn, &linux(), observe(&cut), NOW).unwrap();
        for (machine, os) in [(linux(), Os::Linux), (mac(), Os::Macos)] {
            let lease = claim(&mut conn, &machine, &pin, Operation::Verify(os), at);
            let mut pass = report(&conn, &lease, os, true);
            if let Action::Evidence { evidence, .. } = &mut pass {
                evidence.deferred.push(ResultKey {
                    check: deferred.clone(),
                    hash: "cd".repeat(32).parse().unwrap(),
                    platform: Some(os),
                });
            }
            send(&mut conn, &machine, pass, at).unwrap();
        }
        let phase = train::status(&conn).unwrap().active.unwrap().phase;
        let expected = if promotes {
            Phase::Promoting
        } else {
            Phase::Verifying
        };
        assert_eq!(phase, expected, "at {at}");
    }
}
