//! With `[train] repair_after_verdicts`, a generation's failures are repaired together once it
//! has every verdict (see `ignite_store::hub::train::settled`).

use ignite_core::config::{Candidate, Os};
use ignite_core::fakes::FakeClock;
use ignite_core::ids::InputHash;
use ignite_core::protocol::hub::{ResultKey, TrainFailure, TrainRegression};
use ignite_core::tipround::shared::Policy;
use ignite_core::tipround::shared::train::partial::Part;
use ignite_core::tipround::shared::train::{
    Evidence, Lease, Operation as TrainOperation, Phase, Pin, Record, Settings, VERSION,
};
use ignite_core::traits::Clock;
use ignite_store::hub::{candidate_round, open_in_memory, tickets, train};
use rusqlite::Connection;

use super::super::train_repairs::tests::{file_report, lease, register, report, setup_on, write};
use crate::upkeep::Upkeep;
use crate::upkeep::tests::start;

/// A hub whose policy holds repairs for verdicts when `wait` is set, with a train verified by the
/// Linux host `m-1`.
fn hub(clock: &FakeClock, wait: bool) -> (Connection, Record, ignite_core::ids::TicketId) {
    let conn = open_in_memory().unwrap();
    register(&conn, "m-1", clock.now());
    conn.execute("UPDATE machines SET train_version=?1", [VERSION])
        .unwrap();
    candidate_round::publish(
        &conn,
        &Policy {
            candidate: Candidate {
                enabled: true,
                canonical_hosts: [(Os::Linux, "m-1".into())].into(),
                ..Candidate::default()
            },
            train_version: Some(VERSION),
            train: Some(Settings {
                reference: "refs/builds/cut".into(),
                interval_hours: 6,
                defer_after_minutes: 30,
                switch_off_unattributed: false,
                repair_after_verdicts: wait,
                deadline_minutes: 0,
                helpers: Vec::new(),
            }),
            ..Policy::default()
        },
    )
    .unwrap();
    setup_on(conn, clock.now())
}

fn key(name: &str, pin: &Pin) -> ResultKey {
    ResultKey {
        check: name.parse().unwrap(),
        hash: format!("{:064x}", pin.generation).parse().unwrap(),
        platform: Some(Os::Linux),
    }
}

/// Linux reports its verdicts so far on `required`: `passed` and `failed`.
fn report_verdicts(
    conn: &mut Connection,
    pin: &Pin,
    required: &[&str],
    passed: &[&str],
    failed: &[&str],
    clock: &FakeClock,
) -> Lease {
    report_answers(conn, pin, required, passed, failed, &[], clock)
}

/// As [`report_verdicts`], with `incomplete` the checks Linux gave up on without a verdict.
fn report_answers(
    conn: &mut Connection,
    pin: &Pin,
    required: &[&str],
    passed: &[&str],
    failed: &[&str],
    incomplete: &[&str],
    clock: &FakeClock,
) -> Lease {
    let keys = |names: &[&str]| names.iter().map(|name| key(name, pin)).collect::<Vec<_>>();
    write(conn, |tx| {
        let lease = lease(tx, pin, &TrainOperation::Verify(Os::Linux), clock.now())?;
        train::save_evidence(
            tx,
            &lease,
            &Evidence {
                pin: pin.clone(),
                platform: Os::Linux,
                policy_hash: "d".repeat(64).parse().unwrap(),
                listing_complete: true,
                required: keys(required),
                passed: keys(passed),
                failed: keys(failed),
                dropped_witnesses: Vec::new(),
                deferred: Vec::new(),
                incomplete: keys(incomplete),
            },
            clock.now(),
        )?;
        Ok(lease)
    })
}

fn active(conn: &Connection) -> Record {
    train::status(conn).unwrap().active.unwrap()
}

/// Release train 7 (December 17): a check failed at 3:09 PM, but the repair ticket was filed only
/// at the 3:58 PM deadline. A verifier now posts a failure mid-round as a part of its evidence,
/// and upkeep files the repair ticket at once. The hub still holds the repair itself until the generation has every verdict,
/// so later failures join the same ticket and one repair fixes them all.
#[test]
fn a_failure_posted_mid_round_files_the_repair_ticket_but_holds_the_repair_for_every_verdict() {
    let clock = start();
    let (mut conn, record, original) = hub(&clock, true);
    let pin = record.pin.clone();
    let required = ["rust:a", "rust:b", "rust:c", "pytest:x", "pytest:y"];
    let mut upkeep = Upkeep::new(None).unwrap();

    // The first Rust check fails while the rest of the round has no verdict yet, and the
    // verifier posts it at once as a part of its evidence.
    let lease = write(&mut conn, |tx| {
        let lease = lease(tx, &pin, &TrainOperation::Verify(Os::Linux), clock.now())?;
        let policy: InputHash = "d".repeat(64).parse().unwrap();
        let part = Part {
            policy_hash: policy.clone(),
            required: required.iter().map(|name| key(name, &pin)).collect(),
            passed: Vec::new(),
            failed: vec![key("rust:a", &pin)],
        };
        train::partial::save(tx, &lease, Os::Linux, &part, &policy, clock.now())?;
        Ok(lease)
    });
    clock.advance(60.0);
    let filed = upkeep.pass(&mut conn, clock.now()).unwrap().tickets_filed;
    assert_eq!(filed.len(), 1, "{filed:?}");
    let owner = tickets::load(&conn, &filed[0]).unwrap().unwrap();
    assert!(owner.body.contains("rust:a"), "{}", owner.body);
    assert!(
        owner
            .body
            .contains("accepts the repair only once every check has a verdict"),
        "{}",
        owner.body
    );
    // The repair is held: the generation keeps verifying and its repair window has not started.
    assert!(!train::settled::settled(&conn, &active(&conn)).unwrap());
    assert!(!train::settled::repairable(&conn, &active(&conn), clock.now()).unwrap());
    assert_eq!(active(&conn).phase, Phase::Verifying);
    assert_eq!(active(&conn).defer_at, None);
    // An attribution of the failure is refused until then too.
    let early = TrainRegression {
        lease: lease.clone(),
        failure: TrainFailure::Check {
            result: key("rust:a", &pin),
            report: Box::new(report(&lease, &key("rust:a", &pin), &original)),
        },
    };
    let (status, reply) = file_report(&mut conn, "/regressions/train", &early, "m-1", clock.now());
    assert_eq!(status, 409, "{reply}");

    // The rest of the generation runs: a pytest check fails as well, and joins the same ticket.
    clock.advance(600.0);
    report_verdicts(
        &mut conn,
        &pin,
        &required,
        &["rust:b", "rust:c", "pytest:x"],
        &["rust:a", "pytest:y"],
        &clock,
    );
    assert!(train::settled::settled(&conn, &active(&conn)).unwrap());
    assert!(train::settled::repairable(&conn, &active(&conn), clock.now()).unwrap());
    assert_eq!(
        active(&conn).defer_at,
        Some(clock.now().plus_seconds(30.0 * 60.0))
    );
    clock.advance(60.0);
    let filed = upkeep.pass(&mut conn, clock.now()).unwrap().tickets_filed;
    assert_eq!(filed, vec![owner.id.to_string()]);
    let body = tickets::load(&conn, &filed[0]).unwrap().unwrap().body;
    assert!(
        body.contains("rust:a") && body.contains("pytest:y"),
        "{body}"
    );
}

#[test]
fn a_verifier_that_holds_no_repairs_files_the_first_failure_at_once() {
    let clock = start();
    let (mut conn, record, _) = hub(&clock, false);
    let required = ["rust:a", "rust:b"];
    report_verdicts(&mut conn, &record.pin, &required, &[], &["rust:a"], &clock);
    assert!(active(&conn).defer_at.is_some());
    let filed = Upkeep::new(None)
        .unwrap()
        .pass(&mut conn, clock.now())
        .unwrap()
        .tickets_filed;
    assert_eq!(filed.len(), 1, "{filed:?}");
}

/// Release train 3's own harness did not compile on December 16, and its `XMage` checks had no
/// verdict in any generation. A generation whose only missing verdicts are checks the verifier
/// gave up on settles, files one repair ticket that names them, and accepts that repair.
#[test]
fn checks_given_up_without_a_verdict_settle_the_generation_for_a_repair() {
    let clock = start();
    let (mut conn, record, _) = hub(&clock, true);
    let pin = record.pin.clone();
    let required = [
        "rust:a",
        "rust:b",
        "oracle:x1",
        "oracle:x2",
        "oracle:x3",
        "oracle:x4",
        "pytest:y",
    ];
    let mut upkeep = Upkeep::new(None).unwrap();

    // While `pytest:y` has neither a verdict nor a given-up run, the generation is not settled.
    report_answers(
        &mut conn,
        &pin,
        &required,
        &["rust:b"],
        &["rust:a"],
        &["oracle:x1", "oracle:x2", "oracle:x3", "oracle:x4"],
        &clock,
    );
    assert!(!train::settled::settled(&conn, &active(&conn)).unwrap());
    // The failure is filed at once, but the checks given up on wait for the generation to settle.
    clock.advance(60.0);
    let filed = upkeep.pass(&mut conn, clock.now()).unwrap().tickets_filed;
    assert_eq!(filed.len(), 1, "{filed:?}");
    let body = tickets::load(&conn, &filed[0]).unwrap().unwrap().body;
    assert!(!body.contains("no verdict at the train head"), "{body}");

    clock.advance(600.0);
    report_answers(
        &mut conn,
        &pin,
        &required,
        &["rust:b"],
        &["rust:a"],
        &[
            "oracle:x1",
            "oracle:x2",
            "oracle:x3",
            "oracle:x4",
            "pytest:y",
        ],
        &clock,
    );
    assert!(train::settled::settled(&conn, &active(&conn)).unwrap());
    assert!(train::settled::repairable(&conn, &active(&conn), clock.now()).unwrap());
    clock.advance(60.0);
    let filed = upkeep.pass(&mut conn, clock.now()).unwrap().tickets_filed;
    assert_eq!(filed.len(), 1, "{filed:?}");
    let owner = tickets::load(&conn, &filed[0]).unwrap().unwrap();
    let body = owner.body;
    assert!(body.contains("rust:a"), "{body}");
    assert!(body.contains("no verdict at the train head"), "{body}");
    // A few checks of each family are named, never every one.
    for named in ["oracle:x1", "oracle:x2", "oracle:x3", "pytest:y"] {
        assert!(body.contains(named), "{named}: {body}");
    }
    assert!(!body.contains("oracle:x4"), "{body}");
    assert!(matches!(
        train::repairs::target(&conn, &owner.id).unwrap(),
        train::repairs::Target::Active(_)
    ));
    // Promotion still needs a verdict for every check.
    assert_eq!(active(&conn).phase, Phase::Verifying);
}

/// The same holds when nothing failed: the checks without a verdict alone get a repair.
#[test]
fn a_generation_with_no_failure_files_its_given_up_checks() {
    let clock = start();
    let (mut conn, record, _) = hub(&clock, true);
    let pin = record.pin.clone();
    report_answers(
        &mut conn,
        &pin,
        &["rust:a", "oracle:x"],
        &["rust:a"],
        &[],
        &["oracle:x"],
        &clock,
    );
    clock.advance(60.0);
    let filed = Upkeep::new(None)
        .unwrap()
        .pass(&mut conn, clock.now())
        .unwrap()
        .tickets_filed;
    assert_eq!(filed.len(), 1, "{filed:?}");
    let body = tickets::load(&conn, &filed[0]).unwrap().unwrap().body;
    assert!(body.contains("oracle:x"), "{body}");
    assert_eq!(active(&conn).phase, Phase::Verifying);
}
