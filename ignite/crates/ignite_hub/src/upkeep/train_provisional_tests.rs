//! With `[train] repair_after_verdicts`, a train has one provisional repair ticket (see
//! `upkeep::train_provisional`).

use super::*;
use crate::upkeep::train_provisional;
use ignite_core::tipround::shared::train::{BranchDisposition, Disposition};
use rusqlite::TransactionBehavior;

/// The numbers of the comments on `id` that say more checks joined it.
fn joined_messages(conn: &Connection, id: &str) -> Vec<(u32, String)> {
    tickets::comments(conn, id)
        .unwrap()
        .into_iter()
        .filter(|comment| comment.text.contains("joined this ticket"))
        .map(|comment| (comment.n, comment.text))
        .collect()
}

fn open_owners(conn: &Connection, pin: &Pin) -> Vec<String> {
    train::repairs::owners(conn, pin.train)
        .unwrap()
        .into_iter()
        .map(|(id, _)| id.to_string())
        .filter(|id| ticket_status(conn, id) != Status::Closed)
        .collect()
}

/// Lets the burst of joins go quiet, so that the worker is told about it.
fn end_burst(conn: &mut Connection, upkeep: &mut Upkeep, clock: &FakeClock) {
    clock.advance(train_provisional::QUIET_SECONDS);
    upkeep.pass(conn, clock.now()).unwrap();
}

/// Release train 47: five messages in 13 minutes each interrupted one repair.
#[test]
fn failures_that_keep_arriving_reach_the_worker_in_one_message() {
    let clock = start();
    let (mut conn, record, _) = hub(&clock, true);
    let pin = record.pin.clone();
    let required = ["rust:a", "rust:b", "rust:c", "rust:d", "rust:e"];
    let mut upkeep = Upkeep::new(None).unwrap();
    report_verdicts(&mut conn, &pin, &required, &[], &required[..1], &clock);
    clock.advance(60.0);
    let owner = upkeep.pass(&mut conn, clock.now()).unwrap().tickets_filed[0].clone();
    claim_on(&mut conn, &owner, "m-1", "local_1", clock.now());

    // Each failure arrives before the burst has been quiet for long enough.
    for failed in 2..=4 {
        clock.advance(train_provisional::QUIET_SECONDS - 60.0);
        report_verdicts(&mut conn, &pin, &required, &[], &required[..failed], &clock);
        upkeep.pass(&mut conn, clock.now()).unwrap();
    }
    assert!(joined_messages(&conn, &owner).is_empty());
    let body = tickets::load(&conn, &owner).unwrap().unwrap().body;
    assert!(body.contains("rust:d"), "{body}");
    end_burst(&mut conn, &mut upkeep, &clock);
    let messages = joined_messages(&conn, &owner);
    assert_eq!(messages.len(), 1, "{messages:?}");
    let text = &messages[0].1;
    assert!(
        required[1..4].iter().all(|check| text.contains(check)),
        "{text}"
    );

    // A burst that never goes quiet is still told in the end.
    report_verdicts(&mut conn, &pin, &required, &[], &required, &clock);
    upkeep.pass(&mut conn, clock.now()).unwrap();
    clock.advance(train_provisional::WAIT_SECONDS);
    upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(joined_messages(&conn, &owner).len(), 2);
}

/// Release train 31: a second ticket was filed because the first was claimed, both workers
/// repaired the whole train, and only one repair could land.
#[test]
fn a_claimed_repair_takes_every_family_and_its_worker_gets_one_message_per_batch() {
    let clock = start();
    let (mut conn, record, original) = hub(&clock, true);
    let pin = record.pin.clone();
    let required = ["rust:a", "pytest:x", "pytest:y", "docs:z"];
    let mut upkeep = Upkeep::new(None).unwrap();
    report_verdicts(&mut conn, &pin, &required, &[], &["rust:a"], &clock);
    clock.advance(60.0);
    let owner = upkeep.pass(&mut conn, clock.now()).unwrap().tickets_filed[0].clone();
    claim_on(&mut conn, &owner, "m-1", "local_1", clock.now());
    assert!(joined_messages(&conn, &owner).is_empty());

    // Two checks of a second family fail together, and a later pass sees nothing new.
    let failed = ["rust:a", "pytest:x", "pytest:y"];
    report_verdicts(&mut conn, &pin, &required, &[], &failed, &clock);
    clock.advance(60.0);
    assert_eq!(
        upkeep.pass(&mut conn, clock.now()).unwrap().tickets_filed,
        vec![owner.clone()]
    );
    upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(open_owners(&conn, &pin), vec![owner.clone()]);
    assert!(joined_messages(&conn, &owner).is_empty());
    end_burst(&mut conn, &mut upkeep, &clock);
    let ticket = tickets::load(&conn, &owner).unwrap().unwrap();
    assert!(
        failed.iter().all(|check| ticket.body.contains(check)),
        "{}",
        ticket.body
    );
    let messages = joined_messages(&conn, &owner);
    assert_eq!(messages.len(), 1, "{messages:?}");
    let (n, text) = &messages[0];
    assert!(
        text.contains("`pytest:x`") && text.contains("`pytest:y`") && !text.contains("rust:a"),
        "{text}"
    );
    assert_eq!(ticket.metadata["tell"], json!(n));

    // The next batch is a message of its own.
    let lease = report_verdicts(&mut conn, &pin, &required, &[], &required, &clock);
    clock.advance(60.0);
    upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(open_owners(&conn, &pin), vec![owner.clone()]);
    end_burst(&mut conn, &mut upkeep, &clock);
    assert_eq!(joined_messages(&conn, &owner).len(), 2);

    // A failure traced to a landing stays on the same ticket, which names the landing.
    write(&mut conn, |tx| {
        train::set_phase(tx, &lease, Phase::Repairing, clock.now())
    });
    let lease = write(&mut conn, |tx| {
        super::lease(tx, &pin, &TrainOperation::Attribute(Os::Linux), clock.now())
    });
    let landing = attribute(
        &mut conn,
        &lease,
        &key("docs:z", &pin),
        &original,
        clock.now(),
    );
    assert_eq!(landing, owner);
    upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(open_owners(&conn, &pin), vec![owner.clone()]);
    let named = format!("bbbb of {original} broke docs:z");
    let body = |conn: &Connection| tickets::load(conn, &owner).unwrap().unwrap().body;
    assert!(body(&conn).contains(&named), "{}", body(&conn));
    assert_eq!(joined_messages(&conn, &owner).len(), 2);

    // Once the train excludes that landing, the ticket keeps the other failures, and its worker
    // hears which check left.
    write(&mut conn, |tx| {
        let decision = Disposition {
            pin: pin.clone(),
            source: sha("bbbb"),
            train: BranchDisposition::Removed(sha("cccc")),
            staging: BranchDisposition::Retained,
            owner: owner.parse().unwrap(),
            evidence: vec![key("docs:z", &pin)],
            verified_replacement: None,
        };
        let op = TrainOperation::Exclude(decision.source.clone());
        let lease = super::lease(tx, &pin, &op, clock.now())?;
        train::save_disposition(tx, &lease, &decision, true, clock.now())
    });
    for _ in 0..2 {
        let mut tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
        crate::upkeep::reverted::handoff(&mut tx, clock.now()).unwrap();
        tx.commit().unwrap();
    }
    assert_eq!(ticket_status(&conn, &owner), Status::InProgress);
    assert!(!body(&conn).contains("docs:z"), "{}", body(&conn));
    assert!(body(&conn).contains("rust:a"), "{}", body(&conn));
    let left: Vec<_> = tickets::comments(&conn, &owner)
        .unwrap()
        .into_iter()
        .filter(|comment| comment.text.contains("no longer owns"))
        .collect();
    assert_eq!(left.len(), 1);
    assert!(left[0].text.contains("`docs:z`"), "{}", left[0].text);
    assert_eq!(train::exclusions(&conn).unwrap()[0].owner, original);
}

/// A check whose own ticket closed with an earlier repair joins the ticket that the new
/// generation already has open, so that the generation never has two.
#[test]
fn a_new_generation_has_one_provisional_ticket_when_an_earlier_check_fails_again() {
    let clock = start();
    let (mut conn, record, _) = hub(&clock, true);
    let required = ["rust:a", "docs:z"];
    let mut upkeep = Upkeep::new(None).unwrap();
    report_verdicts(
        &mut conn,
        &record.pin,
        &required,
        &["docs:z"],
        &["rust:a"],
        &clock,
    );
    clock.advance(60.0);
    let first = upkeep.pass(&mut conn, clock.now()).unwrap().tickets_filed[0].clone();
    claim_on(&mut conn, &first, "m-1", "local_1", clock.now());
    let machine: MachineId = "m-1".parse().unwrap();
    finish_append(&mut conn, &machine, &first, "local_1", "cccc", clock.now());
    assert_eq!(ticket_status(&conn, &first), Status::Closed);

    let pin = active(&conn).pin;
    report_verdicts(&mut conn, &pin, &required, &[], &["docs:z"], &clock);
    clock.advance(60.0);
    let second = upkeep.pass(&mut conn, clock.now()).unwrap().tickets_filed[0].clone();
    assert_ne!(second, first);
    report_verdicts(
        &mut conn,
        &pin,
        &required,
        &[],
        &["docs:z", "rust:a"],
        &clock,
    );
    clock.advance(60.0);
    upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(open_owners(&conn, &pin), vec![second.clone()]);
    assert_eq!(owner_checks(&conn, &pin, &second), vec!["docs:z", "rust:a"]);
}
