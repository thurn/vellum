//! A repair ticket that upkeep files at a release train's first failure is offered at once, and
//! one ticket the queue cannot read never stops the queue from offering the others.
//!
//! On December 17 a repair filed while its train was still verifying had no repair deadline,
//! because the train's repair window starts only once the generation has every verdict. Reading
//! the ticket's repair target failed, and that one error failed `/next` for every machine for
//! 42 minutes.

use std::collections::BTreeMap;

use rusqlite::{Connection, TransactionBehavior};
use serde_json::{Value, json};

use ignite_core::config::{Candidate, Os};
use ignite_core::ids::TicketId;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::Policy;
use ignite_core::tipround::shared::train::{Phase, Pin, Record, Settings, TrainId, VERSION};
use ignite_store::hub::{self, train::repairs};

use crate::routes::dispatch::placement_tests::{capacity, record};
use crate::routes::dispatch::speed_tests::fleet;
use crate::routes::dispatch::tests::{at, file, free, open, post, register, start};

/// A hub whose policy sets a 150-minute train deadline and holds repairs for every verdict, with
/// one ordinary ticket ready.
fn hub_with_work() -> (Connection, TicketId) {
    let mut conn = open();
    register(&mut conn);
    publish_policy(&conn);
    let work = file(&mut conn, &[("Feature", &[], &[])]).remove(0);
    (conn, work)
}

/// Makes `jarvis` (`m-1`) the machine that verifies release trains.
fn publish_policy(conn: &Connection) {
    conn.execute(
        "UPDATE machines SET train_version=?1 WHERE id='m-1'",
        [VERSION],
    )
    .unwrap();
    hub::candidate_round::publish(
        conn,
        &Policy {
            candidate: Candidate {
                enabled: true,
                canonical_hosts: [(Os::Macos, "jarvis".into())].into(),
                ..Candidate::default()
            },
            train_version: Some(VERSION),
            train: Some(Settings {
                reference: "refs/builds/cut".into(),
                interval_hours: 6,
                defer_after_minutes: 120,
                switch_off_unattributed: false,
                repair_after_verdicts: true,
                repair_silent_minutes: 0,
                deadline_minutes: 150,
                helpers: Vec::new(),
            }),
            ..Policy::default()
        },
    )
    .unwrap();
}

/// Train 1, still verifying its first generation, with a repair ticket filed for a failure and
/// no repair window started.
fn early_repair(conn: &mut Connection) -> TicketId {
    let id = file(conn, &[("Repair the release", &[repairs::LABEL], &[])]).remove(0);
    let pin = Pin {
        train: TrainId(1),
        generation: 1,
        head: "bbbb".parse().unwrap(),
    };
    let record = Record {
        pin: pin.clone(),
        expected_master: "aaaa".parse().unwrap(),
        cutoff: start(),
        cut: pin.head.clone(),
        started_at: start(),
        phase: Phase::Verifying,
        blocked: None,
        verification_blocks: BTreeMap::new(),
        broken_build: None,
        first_failure_at: None,
        defer_at: None,
        escalate_at: at(21600.0),
        exclusion_conflict: None,
    };
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();
    tx.execute(
        "INSERT INTO train_records(id,record_json) VALUES (1,?1)",
        [json!(record).to_string()],
    )
    .unwrap();
    repairs::save(
        &tx,
        pin.train,
        &id,
        &repairs::Repair {
            cause: repairs::Cause::Unattributed,
            landing: None,
            original_authors: BTreeMap::new(),
            evidence: vec![repairs::Sighting {
                pin,
                platform: Os::Macos,
                result: Some(ResultKey {
                    check: "unit:release".parse().unwrap(),
                    hash: "a".repeat(64).parse().unwrap(),
                    platform: Some(Os::Macos),
                }),
                attribution: None,
                infrastructure: None,
                no_verdict: false,
            }],
            staging_since: None,
        },
    )
    .unwrap();
    tx.commit().unwrap();
    id
}

/// The tickets `/next` offers machines `m-1`, `m-2` and `m-3` in turn.
fn offers(conn: &mut Connection) -> Vec<String> {
    ["m-1", "m-2", "m-3"]
        .iter()
        .enumerate()
        .filter_map(|(i, machine)| {
            let session = format!("s-{i}");
            let (status, reply) = post(conn, "/next", &free(machine, &[&session]), at(1.0));
            assert_eq!(status, 200, "{reply}");
            reply["ticket"].as_str().map(str::to_owned)
        })
        .collect()
}

#[test]
fn a_repair_filed_while_the_train_verifies_is_offered_with_the_other_work() {
    let (mut conn, work) = hub_with_work();
    let repair = early_repair(&mut conn);
    // Until the generation has every verdict, the repair is due by the train's deadline.
    let repairs::Target::Active(target) = repairs::target(&conn, &repair).unwrap() else {
        panic!("the early repair is not active");
    };
    assert_eq!(target.defer_at, at(150.0 * 60.0));
    let offered = offers(&mut conn);
    assert!(offered.contains(&repair.to_string()), "{offered:?}");
    assert!(offered.contains(&work.to_string()), "{offered:?}");
}

/// Asks for work for `machine`, which runs Windows if it is `m-3`.
fn ask(conn: &mut Connection, machine: &str, now: Timestamp) -> Value {
    let mut body = free(machine, &["local_a"]);
    if machine == "m-3" {
        body["os"] = json!("windows");
    }
    let (status, reply) = post(conn, "/next", &body, now);
    assert_eq!(status, 200, "{reply}");
    reply
}

/// Release train 33 was verified on one machine and its repair given to another, which had to
/// build and list everything again.
#[test]
fn a_repair_goes_to_the_machine_that_verified_the_train() {
    // The verifier is the slower machine, and still not twice as slow.
    let mut conn = fleet(["0.6", "1.0", "1.0"], at(1.0));
    publish_policy(&conn);
    let repair = early_repair(&mut conn);
    assert_eq!(ask(&mut conn, "m-2", at(1.0)), Value::Null);
    assert_eq!(ask(&mut conn, "m-3", at(2.0)), Value::Null);
    assert_eq!(ask(&mut conn, "m-1", at(3.0))["ticket"], repair.as_str());
}

#[test]
fn a_repair_waits_ten_minutes_for_a_busy_verifier() {
    let mut conn = fleet(["1.0", "1.0", "1.0"], start());
    publish_policy(&conn);
    let repair = early_repair(&mut conn);
    let mut busy = capacity(true);
    busy.worker_room = 0;
    for (now, offered) in [(1.0, false), (590.0, false), (602.0, true)] {
        record(&conn, "m-1", &busy, at(now));
        record(&conn, "m-2", &capacity(true), at(now));
        let reply = ask(&mut conn, "m-2", at(now));
        assert_eq!(
            reply["ticket"] == repair.as_str(),
            offered,
            "{now}: {reply}"
        );
    }
}

#[test]
fn a_repair_does_not_wait_for_a_verifier_that_is_much_slower() {
    let mut conn = fleet(["0.3", "1.0", "1.0"], at(1.0));
    publish_policy(&conn);
    let repair = early_repair(&mut conn);
    assert_eq!(ask(&mut conn, "m-2", at(1.0))["ticket"], repair.as_str());
}

#[test]
fn a_ticket_whose_repair_cannot_be_read_is_left_out_and_the_rest_are_offered() {
    let (mut conn, work) = hub_with_work();
    let repair = early_repair(&mut conn);
    // Valid JSON that is not a repair: the queue's own SQL still reads it, but the ticket's
    // repair target cannot be decoded.
    conn.execute(
        r#"UPDATE train_repairs SET repair_json='{"evidence":[1]}'"#,
        [],
    )
    .unwrap();
    assert!(repairs::target(&conn, &repair).is_err());
    let offered = offers(&mut conn);
    assert_eq!(offered, vec![work.to_string()]);
}
