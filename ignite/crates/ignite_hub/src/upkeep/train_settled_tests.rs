//! With `[train] repair_after_verdicts`, a generation's failures are repaired together once it
//! has every verdict (see `ignite_store::hub::train::settled`).

use ignite_core::config::{Candidate, Os};
use ignite_core::fakes::FakeClock;
use ignite_core::ids::{InputHash, MachineId};
use ignite_core::protocol::emergency::{EmergencyHeard, HeardFrom};
use ignite_core::protocol::hub::{ResultKey, TrainFailure, TrainRegression, TrainRepairTarget};
use ignite_core::protocol::tickets::{LandedWork, Status};
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::partial::Part;
use ignite_core::tipround::shared::train::{
    Action, Append, Evidence, Lease, Operation as TrainOperation, Phase, Pin, Record, Request,
    Settings, VERSION,
};
use ignite_core::tipround::shared::{Command, Policy};
use ignite_core::traits::Clock;
use ignite_store::hub::{candidate_round, open_in_memory, tickets, train};
use rusqlite::Connection;
use serde_json::{Value, json};

use super::super::train_repairs::tests::{
    attribute, file_report, lease, push, register, report, setup_on, sha, write,
};
use crate::routes::dispatch::tests::{claim, post, release};
use crate::upkeep::Upkeep;
use crate::upkeep::freeze_holds::{self, HOLD_TRAIN};
use crate::upkeep::tests::start;

#[path = "train_provisional_tests.rs"]
mod provisional_tests;

/// A hub whose policy holds repairs for verdicts when `wait` is set, with a train verified by the
/// Linux host `m-1`.
fn hub(clock: &FakeClock, wait: bool) -> (Connection, Record, ignite_core::ids::TicketId) {
    hub_until(clock, wait, 0)
}

/// As [`hub`], with a train deadline `deadline_minutes` after the cut (none for zero).
fn hub_until(
    clock: &FakeClock,
    wait: bool,
    deadline_minutes: u32,
) -> (Connection, Record, ignite_core::ids::TicketId) {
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
                repair_silent_minutes: 0,
                deadline_minutes,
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
                failed_listings: Vec::new(),
                listing_failures: std::collections::BTreeMap::new(),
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

/// The checks of the generation in the train hold tests.
const REQUIRED: [&str; 3] = ["rust:a", "rust:b", "rust:c"];

/// Linux fails `rust:a` with the rest of the generation still running, upkeep files the repair
/// ticket, and its worker claims it and releases it with `hold`. Returns the ticket.
fn save_repair(conn: &mut Connection, pin: &Pin, clock: &FakeClock, hold: Value) -> String {
    report_verdicts(conn, pin, &REQUIRED, &[], &["rust:a"], clock);
    clock.advance(60.0);
    let filed = Upkeep::new(None)
        .unwrap()
        .pass(conn, clock.now())
        .unwrap()
        .tickets_filed;
    assert_eq!(filed.len(), 1, "{filed:?}");
    let owner = filed[0].clone();
    let (status, reply) = post(conn, "/claims", &claim(&owner, "local_a"), clock.now());
    assert_eq!(status, 200, "{reply}");
    let mut body = release(&owner, "local_a");
    body["reason"] = json!("The fix of rust:a is saved.");
    body["hold"] = hold;
    let (status, reply) = post(conn, "/release", &body, clock.now());
    assert_eq!(status, 200, "{reply}");
    owner
}

/// Linux reports a verdict for every check of the generation: it is settled.
fn settle(conn: &mut Connection, pin: &Pin, clock: &FakeClock) {
    report_verdicts(
        conn,
        pin,
        &REQUIRED,
        &["rust:b", "rust:c"],
        &["rust:a"],
        clock,
    );
    assert!(train::settled::settled(conn, &active(conn)).unwrap());
}

fn deferred(conn: &Connection, id: &str) -> Option<Timestamp> {
    tickets::load(conn, id).unwrap().unwrap().defer_until
}

fn marked(conn: &Connection, id: &str) -> bool {
    tickets::load(conn, id)
        .unwrap()
        .unwrap()
        .metadata
        .contains_key(HOLD_TRAIN)
}

fn comments(conn: &Connection, id: &str) -> String {
    tickets::comments(conn, id)
        .unwrap()
        .into_iter()
        .map(|c| c.text)
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn a_new_failure_wakes_a_saved_repair_before_settlement() {
    let clock = start();
    let (mut conn, record, _) = hub_until(&clock, true, 150);
    let owner = save_repair(&mut conn, &record.pin, &clock, json!("train"));
    let mut upkeep = Upkeep::new(None).unwrap();
    clock.advance(60.0);
    upkeep.pass(&mut conn, clock.now()).unwrap();
    assert!(marked(&conn, &owner));
    report_verdicts(
        &mut conn,
        &record.pin,
        &REQUIRED,
        &[],
        &["rust:a", "rust:b"],
        &clock,
    );
    clock.advance(60.0);
    upkeep.pass(&mut conn, clock.now()).unwrap();
    assert!(!train::settled::settled(&conn, &record).unwrap());
    assert!(!marked(&conn, &owner));
    assert_eq!(deferred(&conn, &owner), None);
    assert!(comments(&conn, &owner).contains("rust:b"));
}

/// Release train 15: a repair saved with a hold until the deadline stayed deferred for 107
/// minutes after its generation settled. With `--hold-until train` the next upkeep pass after
/// settlement offers the saved repair, and no pass before settlement does.
#[test]
fn a_repair_held_for_the_train_is_offered_once_its_generation_settles() {
    let clock = start();
    let (mut conn, record, _) = hub_until(&clock, true, 150);
    let deadline = record.started_at.plus_seconds(150.0 * 60.0);
    let pin = record.pin.clone();
    let owner = save_repair(&mut conn, &pin, &clock, json!("train"));
    assert_eq!(deferred(&conn, &owner), Some(deadline));
    assert!(marked(&conn, &owner));
    let held = format!(
        "Held until generation {} of release train {}",
        pin.generation, pin.train.0
    );
    assert!(
        comments(&conn, &owner).contains(&held),
        "{}",
        comments(&conn, &owner)
    );

    // Verification goes on: no pass offers the repair.
    clock.advance(600.0);
    assert_eq!(freeze_holds::sync(&mut conn, clock.now()).unwrap(), 0);
    assert_eq!(deferred(&conn, &owner), Some(deadline));
    assert!(
        !tickets::ready(&conn, clock.now())
            .unwrap()
            .iter()
            .any(|id| id.as_str() == owner)
    );

    // The generation settles long before the deadline, and the next pass offers the repair.
    clock.advance(600.0);
    settle(&mut conn, &pin, &clock);
    assert!(clock.now() < deadline);
    assert_eq!(freeze_holds::sync(&mut conn, clock.now()).unwrap(), 1);
    assert_eq!(deferred(&conn, &owner), None);
    assert!(!marked(&conn, &owner));
    assert!(comments(&conn, &owner).contains("now accepts the repair"));
    assert!(
        tickets::ready(&conn, clock.now())
            .unwrap()
            .iter()
            .any(|id| id.as_str() == owner)
    );
}

/// A generation that never settles still gives the saved repair back at the deadline, when the
/// train accepts a repair at its first failure.
#[test]
fn a_repair_held_for_the_train_waits_until_the_deadline_without_settlement() {
    let clock = start();
    let (mut conn, record, _) = hub_until(&clock, true, 150);
    let deadline = record.started_at.plus_seconds(150.0 * 60.0);
    let owner = save_repair(&mut conn, &record.pin, &clock, json!("train"));

    clock.set(deadline.plus_seconds(-60.0));
    assert_eq!(freeze_holds::sync(&mut conn, clock.now()).unwrap(), 0);
    assert_eq!(deferred(&conn, &owner), Some(deadline));

    clock.set(deadline.plus_seconds(60.0));
    assert!(!train::settled::settled(&conn, &active(&conn)).unwrap());
    assert!(
        tickets::ready(&conn, clock.now())
            .unwrap()
            .iter()
            .any(|id| id.as_str() == owner)
    );
    freeze_holds::sync(&mut conn, clock.now()).unwrap();
    assert!(!marked(&conn, &owner));
    assert!(
        comments(&conn, &owner).contains("reached"),
        "{}",
        comments(&conn, &owner)
    );
}

/// A hold until a time that the worker chose is theirs: settlement does not end it.
#[test]
fn a_hold_until_a_time_survives_the_generation_settling() {
    let clock = start();
    let (mut conn, record, _) = hub_until(&clock, true, 150);
    let until = record.started_at.plus_seconds(120.0 * 60.0);
    let owner = save_repair(&mut conn, &record.pin, &clock, json!({"until": until}));
    assert!(!marked(&conn, &owner));
    clock.advance(600.0);
    settle(&mut conn, &record.pin, &clock);
    assert_eq!(freeze_holds::sync(&mut conn, clock.now()).unwrap(), 0);
    Upkeep::new(None)
        .unwrap()
        .pass(&mut conn, clock.now())
        .unwrap();
    assert_eq!(deferred(&conn, &owner), Some(until));
}

/// The train moves to its next generation while the repair is held: the hold ends so that the
/// next worker reassesses the saved fix, and the hub's repair target names the new generation,
/// so an append prepared for the old one is refused as a changed target.
#[test]
fn a_repair_held_for_the_train_wakes_when_the_generation_changes() {
    let clock = start();
    let (mut conn, record, _) = hub_until(&clock, true, 150);
    let pin = record.pin.clone();
    let owner = save_repair(&mut conn, &pin, &clock, json!("train"));

    clock.advance(600.0);
    write(&mut conn, |tx| {
        let lease = lease(tx, &pin, &TrainOperation::Verify(Os::Linux), clock.now())?;
        train::set_phase(tx, &lease, Phase::Repairing, clock.now())?;
        push(
            tx,
            &pin,
            TrainOperation::Repair(sha("bbbb")),
            Some(sha("bbbb")),
            sha("cccc"),
            clock.now(),
        )
    });
    let next = active(&conn).pin;
    assert_ne!(next, pin);
    assert_eq!(freeze_holds::sync(&mut conn, clock.now()).unwrap(), 1);
    assert_eq!(deferred(&conn, &owner), None);
    assert!(!marked(&conn, &owner));
    let moved = format!(
        "moved from generation {} to generation {}",
        pin.generation, next.generation
    );
    assert!(
        comments(&conn, &owner).contains(&moved),
        "{}",
        comments(&conn, &owner)
    );
    let train::repairs::Target::Active(target) =
        train::repairs::target(&conn, &owner.parse().unwrap()).unwrap()
    else {
        panic!("the repair should still target the train");
    };
    assert_eq!(target.pin, next);
}

/// A train hold asked for when the generation already accepts the repair holds nothing.
#[test]
fn a_train_hold_holds_nothing_once_the_generation_accepts_the_repair() {
    let clock = start();
    let (mut conn, record, _) = hub_until(&clock, false, 150);
    let owner = save_repair(&mut conn, &record.pin, &clock, json!("train"));
    assert_eq!(deferred(&conn, &owner), None);
    assert!(!marked(&conn, &owner));
    assert!(comments(&conn, &owner).contains("Not held"));
}

fn active_target(conn: &Connection, id: &str) -> TrainRepairTarget {
    match train::repairs::target(conn, &id.parse().unwrap()).unwrap() {
        train::repairs::Target::Active(target) => target,
        other => panic!("expected active target for {id}: {other:?}"),
    }
}

fn append_request(
    id: &str,
    session: &str,
    target: TrainRepairTarget,
    head: &str,
    at: Timestamp,
) -> Command {
    Command::Train(Box::new(Request {
        version: VERSION,
        action: Action::Append(Box::new(Append {
            reference: "refs/builds/cut".into(),
            target,
            ticket: id.parse().unwrap(),
            session: session.parse().unwrap(),
            tree: "tree-01".parse().unwrap(),
            work: LandedWork {
                commits: vec![sha(head)],
                files: vec!["src/fix.rs".into()],
                emergency_heard: Some(EmergencyHeard {
                    at,
                    from: HeardFrom::Hub,
                    emergency: None,
                }),
                ..LandedWork::default()
            },
            touched_families: None,
        })),
    }))
}

fn finish_append(
    conn: &mut Connection,
    machine: &MachineId,
    id: &str,
    session: &str,
    head: &str,
    at: Timestamp,
) {
    let target = active_target(conn, id);
    let grant = candidate_round::apply_by(
        conn,
        machine,
        &append_request(id, session, target, head, at),
        at,
    )
    .unwrap()
    .train
    .unwrap();
    assert!(grant.push_authorized);
    candidate_round::apply_by(
        conn,
        machine,
        &Command::Train(Box::new(Request {
            version: VERSION,
            action: Action::Observed {
                lease: grant.lease.unwrap(),
                effect: grant.effect.unwrap().intent.id(),
                remote: Some(sha(head)),
            },
        })),
        at,
    )
    .unwrap();
}

fn claim_on(conn: &mut Connection, id: &str, machine: &str, session: &str, at: Timestamp) {
    let mut body = claim(id, session);
    body["machine"] = json!(machine);
    assert_eq!(post(conn, "/claims", &body, at).0, 200);
}

fn owner_checks(conn: &Connection, pin: &Pin, id: &str) -> Vec<String> {
    train::repairs::owners(conn, pin.train)
        .unwrap()
        .into_iter()
        .find(|(ticket, _)| ticket.as_str() == id)
        .unwrap()
        .1
        .evidence
        .into_iter()
        .filter_map(|s| s.result.map(|r| r.check.to_string()))
        .collect()
}

fn ticket_status(conn: &Connection, id: &str) -> Status {
    tickets::load(conn, id).unwrap().unwrap().status
}

fn open_two_claimed_provisionals(
    conn: &mut Connection,
    pin: &Pin,
    required: &[&str],
    upkeep: &mut Upkeep,
    clock: &FakeClock,
) -> (String, String) {
    // First failure opens `first` (claimed); another family opens `second`.
    report_verdicts(conn, pin, required, &[], &["rust:a"], clock);
    clock.advance(60.0);
    let first = upkeep.pass(conn, clock.now()).unwrap().tickets_filed[0].clone();
    claim_on(conn, &first, "m-1", "local_1", clock.now());

    report_verdicts(conn, pin, required, &[], &["rust:a", "pytest:x"], clock);
    clock.advance(60.0);
    let second = upkeep.pass(conn, clock.now()).unwrap().tickets_filed[0].clone();
    assert_ne!(second, first);

    // Same-family failures reuse their matching owner, and repeat sightings are deduplicated.
    report_verdicts(
        conn,
        pin,
        required,
        &[],
        &["rust:a", "rust:b", "pytest:x", "pytest:y"],
        clock,
    );
    clock.advance(60.0);
    assert_eq!(
        upkeep.pass(conn, clock.now()).unwrap().tickets_filed.len(),
        2
    );
    assert!(
        upkeep
            .pass(conn, clock.now())
            .unwrap()
            .tickets_filed
            .is_empty()
    );
    claim_on(conn, &second, "m-2", "local_2", clock.now());

    // A third family overflows onto the earliest open provisional owner instead of opening a third.
    report_verdicts(conn, pin, required, &[], required, clock);
    clock.advance(60.0);
    assert_eq!(
        upkeep.pass(conn, clock.now()).unwrap().tickets_filed,
        vec![first.clone()]
    );
    assert_eq!(train::repairs::owners(conn, pin.train).unwrap().len(), 2);
    assert_eq!(
        owner_checks(conn, pin, &first),
        vec!["rust:a", "rust:b", "docs:z"]
    );
    assert_eq!(
        owner_checks(conn, pin, &second),
        vec!["pytest:x", "pytest:y"]
    );
    (first, second)
}

#[test]
fn claimed_provisional_repair_splits_second_family_through_overflow_attribution_and_recut() {
    let clock = start();
    let (mut conn, record, original) = hub(&clock, false);
    register(&conn, "m-2", clock.now());
    let pin = record.pin.clone();
    let required = ["rust:a", "rust:b", "pytest:x", "pytest:y", "docs:z"];
    let mut upkeep = Upkeep::new(None).unwrap();
    let (first, second) =
        open_two_claimed_provisionals(&mut conn, &pin, &required, &mut upkeep, &clock);

    // Settled generation 1: `first` appends and advances to gen 2; `second`'s stale append fails.
    let second_stale = active_target(&conn, &second);
    let (m1, m2): (MachineId, MachineId) = ("m-1".parse().unwrap(), "m-2".parse().unwrap());
    finish_append(&mut conn, &m1, &first, "local_1", "cccc", clock.now());
    assert_eq!(ticket_status(&conn, &first), Status::Closed);
    let gen2 = active(&conn);
    assert_eq!(
        (gen2.pin.generation, gen2.phase),
        (pin.generation + 1, Phase::Verifying)
    );
    let err = candidate_round::apply_by(
        &mut conn,
        &m2,
        &append_request(&second, "local_2", second_stale, "dddd", clock.now()),
        clock.now(),
    )
    .unwrap_err();
    assert!(err.to_string().contains("target changed"), "{err}");
    assert_eq!(active_target(&conn, &second).pin, gen2.pin);

    // Gen 2: `second` keeps owning `pytest:*`; confirmed attribution reassigns both and closes it.
    let gen2_lease = report_verdicts(
        &mut conn,
        &gen2.pin,
        &required,
        &["rust:a", "rust:b", "docs:z"],
        &["pytest:x", "pytest:y"],
        &clock,
    );
    clock.advance(60.0);
    assert_eq!(
        upkeep.pass(&mut conn, clock.now()).unwrap().tickets_filed,
        vec![second.clone()]
    );
    assert_eq!(ticket_status(&conn, &first), Status::Closed);
    assert_eq!(ticket_status(&conn, &second), Status::InProgress);

    let attr_lease = write(&mut conn, |tx| {
        train::set_phase(tx, &gen2_lease, Phase::Repairing, clock.now())?;
        lease(
            tx,
            &gen2.pin,
            &TrainOperation::Attribute(Os::Linux),
            clock.now(),
        )
    });
    let landed = attribute(
        &mut conn,
        &attr_lease,
        &key("pytest:x", &gen2.pin),
        &original,
        clock.now(),
    );
    assert_ne!(landed, second);
    assert_eq!(ticket_status(&conn, &second), Status::InProgress);
    assert_eq!(
        attribute(
            &mut conn,
            &attr_lease,
            &key("pytest:y", &gen2.pin),
            &original,
            clock.now()
        ),
        landed
    );
    assert_eq!(ticket_status(&conn, &second), Status::Closed);
    assert!(
        upkeep
            .pass(&mut conn, clock.now())
            .unwrap()
            .tickets_filed
            .is_empty()
    );
}

/// Release train 52's repair ticket was open all night while the hub held the repair for the
/// generation's verdicts, and it kept the six-hour escalation from being filed.
#[test]
fn a_held_repair_does_not_hide_the_six_hour_escalation() {
    let clock = start();
    let (mut conn, record, _) = hub(&clock, true);
    let required = ["rust:a", "rust:b"];
    report_verdicts(&mut conn, &record.pin, &required, &[], &["rust:a"], &clock);
    let mut upkeep = Upkeep::new(None).unwrap();
    let filed = upkeep.pass(&mut conn, clock.now()).unwrap().tickets_filed;
    assert_eq!(filed.len(), 1, "{filed:?}");
    let escalate = |conn: &mut Connection, clock: &FakeClock| {
        crate::upkeep::master_lag::trains::escalate_train(conn, clock.now()).unwrap()
    };

    clock.advance(6.0 * 3600.0 - 1.0);
    assert!(escalate(&mut conn, &clock).is_none());
    clock.advance(1.0);
    let ticket = escalate(&mut conn, &clock).unwrap().ticket;
    let escalation = tickets::load(&conn, &ticket).unwrap().unwrap();
    assert_eq!(
        escalation.title,
        "Release train 1 has been active for six hours"
    );
    assert!(
        !crate::upkeep::justiciar::parked_master_lag(&conn, &escalation, clock.now()).unwrap(),
        "a worker must be offered the escalation"
    );
}

/// Once the hub accepts the repair, its ticket owns the train's delay.
#[test]
fn a_repair_the_hub_accepts_owns_the_six_hour_escalation() {
    let clock = start();
    let (mut conn, record, _) = hub(&clock, true);
    let required = ["rust:a", "rust:b"];
    report_verdicts(
        &mut conn,
        &record.pin,
        &required,
        &["rust:b"],
        &["rust:a"],
        &clock,
    );
    let mut upkeep = Upkeep::new(None).unwrap();
    upkeep.pass(&mut conn, clock.now()).unwrap();
    clock.advance(6.0 * 3600.0);
    assert!(
        crate::upkeep::master_lag::trains::escalate_train(&mut conn, clock.now())
            .unwrap()
            .is_none()
    );
}
