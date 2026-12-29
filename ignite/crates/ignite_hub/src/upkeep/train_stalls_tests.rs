use ignite_core::config::{Candidate, Os};
use ignite_core::fakes::FakeClock;
use ignite_core::ids::{CheckName, Commit, InputHash, MachineId};
use ignite_core::protocol::hub::ResultKey;
use ignite_core::protocol::tickets::{Status, Ticket};
use ignite_core::tipround::shared::train::partial::Part;
use ignite_core::tipround::shared::train::{
    Action, Evidence, ExclusionConflict, Mutation, Operation as TrainOp, Request, RoundOutcome,
    Settings, VERSION,
};
use ignite_core::tipround::shared::{Command, Policy};
use ignite_core::traits::Clock;
use ignite_store::hub::open_in_memory;
use rusqlite::{Transaction, TransactionBehavior};

use super::*;
use crate::upkeep::clearing;
use crate::upkeep::clearing_kinds::Fault;
use crate::upkeep::filing::Change;
use crate::upkeep::tests::{all_tickets, comment_count, start};

const MINUTE: f64 = 60.0;
const ERROR: &str = "a train obligation disappeared or changed inputs";

fn sha(text: &str) -> Commit {
    text.parse().unwrap()
}

fn writer() -> MachineId {
    "m-1".parse().unwrap()
}

fn write(conn: &mut Connection, action: impl FnOnce(&Transaction<'_>)) {
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();
    action(&tx);
    tx.commit().unwrap();
}

/// A hub whose release train has just been cut and is verifying generation 1 on Linux.
fn verifying() -> (Connection, FakeClock, Pin) {
    let clock = start();
    let now = clock.now();
    let mut conn = open_in_memory().unwrap();
    conn.execute(
        "INSERT INTO machines(id, name, os, cores, memory_mb, version, last_seen, train_version)
         VALUES ('m-1', 'verifier', 'linux', 8, 8192, 'x', ?1, ?2)",
        rusqlite::params![now.to_string(), VERSION],
    )
    .unwrap();
    candidate_round::publish(
        &conn,
        &Policy {
            candidate: Candidate {
                enabled: true,
                revert_first: true,
                canonical_hosts: [(Os::Linux, "verifier".into())].into(),
                ..Candidate::default()
            },
            train_version: Some(VERSION),
            train: Some(Settings {
                reference: "refs/builds/cut".into(),
                interval_hours: 6,
                defer_after_minutes: 120,
                switch_off_unattributed: false,
                repair_after_verdicts: false,
                repair_silent_minutes: 0,
                deadline_minutes: 0,
                helpers: Vec::new(),
            }),
            auto_freeze: false,
            ..Policy::default()
        },
    )
    .unwrap();
    candidate_round::accept(&conn, &sha("bbbb"), now, false).unwrap();
    let command = Command::Train(Box::new(Request {
        version: VERSION,
        action: Action::Poll {
            platform: Os::Linux,
            master: sha("aaaa"),
            staging: sha("bbbb"),
            history: vec![sha("bbbb")],
            remote: None,
        },
    }));
    let pin = candidate_round::apply_by(&mut conn, &writer(), &command, now)
        .unwrap()
        .train
        .unwrap()
        .status
        .active
        .unwrap()
        .pin;
    write(&mut conn, |tx| {
        let operation = TrainOp::Cut;
        let effect = Mutation {
            lease: train::claim(tx, &pin, &operation, &writer(), now, now.plus_seconds(60.0))
                .unwrap(),
            operation,
            expected_ref: None,
            target: sha("bbbb"),
        };
        assert_eq!(train::intent(tx, &effect, now).unwrap(), train::Intent::New);
        assert_eq!(
            train::observe(tx, &effect.lease, &effect.id(), Some(&effect.target), now).unwrap(),
            train::Completion::Finalized
        );
    });
    assert_eq!(
        train::status(&conn).unwrap().active.unwrap().phase,
        Phase::Verifying
    );
    (conn, clock, pin)
}

fn key(index: usize) -> ResultKey {
    ResultKey {
        check: CheckName::new(format!("unit:check{index}")).unwrap(),
        hash: InputHash::new("a".repeat(64)).unwrap(),
        platform: Some(Os::Linux),
    }
}

/// The Linux verifier reports a complete listing of four checks, the first `verdicts` of them
/// passed.
fn report(conn: &mut Connection, pin: &Pin, verdicts: usize, now: Timestamp) {
    let evidence = Evidence {
        pin: pin.clone(),
        platform: Os::Linux,
        policy_hash: InputHash::new("c".repeat(64)).unwrap(),
        listing_complete: true,
        required: (0..4).map(key).collect(),
        passed: (0..verdicts).map(key).collect(),
        failed: Vec::new(),
        dropped_witnesses: Vec::new(),
        deferred: Vec::new(),
        incomplete: Vec::new(),
        failed_listings: Vec::new(),
        listing_failures: std::collections::BTreeMap::new(),
    };
    write(conn, |tx| {
        let operation = TrainOp::Verify(Os::Linux);
        let lease =
            train::claim(tx, pin, &operation, &writer(), now, now.plus_seconds(60.0)).unwrap();
        train::save_evidence(tx, &lease, &evidence, now).unwrap();
    });
}

/// A Linux round that ended at `now` with `ERROR`.
fn failed_round(conn: &mut Connection, pin: &Pin, now: Timestamp) {
    write(conn, |tx| {
        train::save_round(
            tx,
            &RoundOutcome {
                pin: pin.clone(),
                platform: Os::Linux,
                started_at: now.plus_seconds(-MINUTE),
                ended_at: now,
                ran: 0,
                cached: 0,
                verdicts: 0,
                error: Some(ERROR.into()),
                waiting: None,
            },
        )
        .unwrap();
    });
}

/// Every ticket filed for a stalled platform, oldest first.
fn stall_tickets(conn: &Connection, now: Timestamp) -> Vec<Ticket> {
    let mut found: Vec<Ticket> = all_tickets(conn, now)
        .into_iter()
        .filter(|ticket| Fault::of(&ticket.metadata).is_some_and(|f| f.category == CATEGORY))
        .collect();
    found.sort_by_key(|ticket| ticket.created_at);
    found
}

fn subject(ticket: &Ticket) -> String {
    Fault::of(&ticket.metadata).unwrap().subject
}

#[test]
fn a_platform_gaining_verdicts_files_nothing() {
    let (mut conn, clock, pin) = verifying();
    for verdicts in 1..=4 {
        clock.advance(20.0 * MINUTE);
        report(&mut conn, &pin, verdicts, clock.now());
        failed_round(&mut conn, &pin, clock.now());
        clock.advance(10.0 * MINUTE);
        assert!(file(&mut conn, clock.now()).unwrap().is_empty());
    }
    assert!(stall_tickets(&conn, clock.now()).is_empty());
}

/// The Linux verifier on release train 1 stored one verdict, then every round failed with the
/// same error for 50 minutes and nothing alerted.
#[test]
fn thirty_one_minutes_without_a_verdict_files_one_p0_until_verdicts_grow() {
    let (mut conn, clock, pin) = verifying();
    report(&mut conn, &pin, 1, clock.now());
    clock.advance(30.0 * MINUTE);
    failed_round(&mut conn, &pin, clock.now());
    assert!(file(&mut conn, clock.now()).unwrap().is_empty());

    clock.advance(MINUTE);
    let filed = file(&mut conn, clock.now()).unwrap();
    assert_eq!(filed.len(), 1);
    assert_eq!(filed[0].change, Change::Created);
    for _ in 0..3 {
        clock.advance(5.0 * MINUTE);
        failed_round(&mut conn, &pin, clock.now());
        let again = file(&mut conn, clock.now()).unwrap();
        assert_eq!(again[0].change, Change::Unchanged);
        clearing::close_cleared(&mut conn, clock.now()).unwrap();
    }
    let stalled = stall_tickets(&conn, clock.now());
    assert_eq!(stalled.len(), 1);
    let ticket = &stalled[0];
    assert_eq!(ticket.priority, 0);
    assert_eq!(ticket.status, Status::Open);
    assert_eq!(subject(ticket), format!("{}/1", pin.train.0));
    let body = &ticket.body;
    assert!(body.contains(ERROR), "{body}");
    assert!(body.contains("3 required checks have no verdict"), "{body}");

    clock.advance(MINUTE);
    report(&mut conn, &pin, 2, clock.now());
    let closed = clearing::close_cleared(&mut conn, clock.now()).unwrap();
    assert_eq!(closed, [ticket.id.to_string()]);
    assert_eq!(stall_tickets(&conn, clock.now())[0].status, Status::Closed);
    assert!(file(&mut conn, clock.now()).unwrap().is_empty());
}

/// A round that stored verdicts ended before the next one started, so the next round still
/// running 31 minutes later is not a stall.
#[test]
fn a_round_still_running_after_a_gain_is_not_a_stall() {
    let (mut conn, clock, pin) = verifying();
    clock.advance(20.0 * MINUTE);
    report(&mut conn, &pin, 1, clock.now());
    write(&mut conn, |tx| {
        train::save_round(
            tx,
            &RoundOutcome {
                pin: pin.clone(),
                platform: Os::Linux,
                started_at: clock.now().plus_seconds(-20.0 * MINUTE),
                ended_at: clock.now(),
                ran: 1,
                cached: 0,
                verdicts: 1,
                error: None,
                waiting: None,
            },
        )
        .unwrap();
    });
    clock.advance(31.0 * MINUTE);
    assert!(file(&mut conn, clock.now()).unwrap().is_empty());
}

/// A change in the required checks starts generation 2 without recording when. Its window
/// starts when upkeep first sees it, not at the cut.
#[test]
fn a_new_generation_starts_a_fresh_window() {
    let (mut conn, clock, pin) = verifying();
    clock.advance(31.0 * MINUTE);
    failed_round(&mut conn, &pin, clock.now());
    assert_eq!(file(&mut conn, clock.now()).unwrap().len(), 1);

    conn.execute(
        "UPDATE train_records SET record_json=json_set(record_json, '$.pin.generation', 2)
         WHERE id=?1",
        [pin.train.0 as i64],
    )
    .unwrap();
    clock.advance(MINUTE);
    assert!(file(&mut conn, clock.now()).unwrap().is_empty());
    clearing::close_cleared(&mut conn, clock.now()).unwrap();
    let first = &stall_tickets(&conn, clock.now())[0];
    assert_eq!(first.status, Status::Closed);
    assert!(
        first
            .close_reason
            .as_deref()
            .unwrap()
            .contains("generation 2")
    );

    clock.advance(30.0 * MINUTE);
    let generation_2 = Pin {
        generation: 2,
        ..pin.clone()
    };
    failed_round(&mut conn, &generation_2, clock.now());
    assert!(file(&mut conn, clock.now()).unwrap().is_empty());
    clock.advance(MINUTE);
    assert_eq!(file(&mut conn, clock.now()).unwrap().len(), 1);
    let stalled = stall_tickets(&conn, clock.now());
    assert_eq!(stalled.len(), 2);
    assert_eq!(subject(&stalled[1]), format!("{}/2", pin.train.0));
}

/// On release train 3 the first macOS round was still building 31 minutes after the cut, and a
/// ticket was filed for a platform that was working normally. A daemon that does not post during
/// a round reports only when it ends, so with no round ended the platform gets the longer limit,
/// counted from the cut.
#[test]
fn a_first_round_still_running_waits_for_the_hung_limit() {
    let (mut conn, clock, _) = verifying();
    clock.advance(HUNG_SECONDS - MINUTE);
    assert!(file(&mut conn, clock.now()).unwrap().is_empty());
    clock.advance(2.0 * MINUTE);
    assert_eq!(file(&mut conn, clock.now()).unwrap().len(), 1);
    let body = stall_tickets(&conn, clock.now())[0].body.clone();
    assert!(
        body.contains("listing of required checks is incomplete"),
        "{body}"
    );
    assert!(body.contains("No round on this platform"), "{body}");
}

/// Six hours after the cut the train's own escalation is open, so the stall goes on it.
#[test]
fn a_stall_the_six_hour_escalation_owns_is_added_to_it() {
    let (mut conn, clock, pin) = verifying();
    clock.advance(6.0 * 3600.0);
    let escalation = trains::escalate_train(&mut conn, clock.now())
        .unwrap()
        .unwrap();
    let before = comment_count(&conn, &escalation.ticket);
    failed_round(&mut conn, &pin, clock.now());
    let filed = file(&mut conn, clock.now()).unwrap();
    assert_eq!(filed[0].ticket, escalation.ticket);
    assert_eq!(filed[0].change, Change::Commented);
    assert_eq!(comment_count(&conn, &escalation.ticket), before + 1);
    assert!(stall_tickets(&conn, clock.now()).is_empty());
}

/// A `[train] helpers` machine is not a platform of the train: its verdicts reach the train
/// through the owner's evidence, and a portable batch it leases goes back to the queue when it
/// stops renewing. So a helper that went offline hours ago files nothing while the canonical
/// verifier keeps gaining verdicts.
#[test]
fn an_offline_helper_files_nothing() {
    let (mut conn, clock, pin) = verifying();
    let mut policy = candidate_round::policy(&conn).unwrap().unwrap();
    policy.train.as_mut().unwrap().helpers = vec!["helper".into()];
    candidate_round::publish(&conn, &policy).unwrap();
    conn.execute(
        "INSERT INTO machines(id, name, os, cores, memory_mb, version, last_seen, train_version)
         VALUES ('m-2', 'helper', 'macos', 8, 8192, 'x', ?1, ?2)",
        rusqlite::params![
            clock.now().plus_seconds(-3.0 * HUNG_SECONDS).to_string(),
            VERSION
        ],
    )
    .unwrap();
    for verdicts in 1..=4 {
        clock.advance(HUNG_SECONDS / 2.0);
        report(&mut conn, &pin, verdicts, clock.now());
        assert!(file(&mut conn, clock.now()).unwrap().is_empty());
    }
    assert!(stall_tickets(&conn, clock.now()).is_empty());
    assert_eq!(train::status(&conn).unwrap().active.unwrap().pin, pin);
}

/// The Linux verifier's round posts a part during its round: the first `passed` of four
/// listed checks, or only that it is alive when `passed` is `None`.
fn post(conn: &mut Connection, pin: &Pin, passed: Option<usize>, now: Timestamp) {
    let policy = InputHash::new("c".repeat(64)).unwrap();
    let part = Part {
        policy_hash: policy.clone(),
        required: passed.map_or_else(Vec::new, |_| (0..4).map(key).collect()),
        passed: (0..passed.unwrap_or(0)).map(key).collect(),
        failed: Vec::new(),
    };
    write(conn, |tx| {
        let operation = TrainOp::Verify(Os::Linux);
        let lease =
            train::claim(tx, pin, &operation, &writer(), now, now.plus_seconds(60.0)).unwrap();
        train::partial::save(tx, &lease, Os::Linux, &part, &policy, now).unwrap();
    });
}

/// Release train 7's first macOS round ran for 74 minutes after a round of the generation had
/// ended without a verdict. It reported only at its end, so upkeep filed a stall ticket at 72
/// minutes. A round that posts as it goes is progress, even while it only builds.
#[test]
fn a_long_round_posting_its_verdicts_files_nothing() {
    let (mut conn, clock, pin) = verifying();
    clock.advance(MINUTE);
    failed_round(&mut conn, &pin, clock.now());
    for minutes in (10..=110).step_by(10) {
        clock.advance(10.0 * MINUTE);
        // The round builds for 50 minutes, then passes a check every half hour.
        let passed = (minutes >= 60).then(|| (minutes - 30) / 30);
        post(&mut conn, &pin, passed, clock.now());
        assert!(
            file(&mut conn, clock.now()).unwrap().is_empty(),
            "{minutes} minutes"
        );
    }
    assert!(stall_tickets(&conn, clock.now()).is_empty());
}

/// A round under way that stops posting has hung or died, even though it never reported an end.
#[test]
fn a_round_that_stops_posting_is_a_stall() {
    let (mut conn, clock, pin) = verifying();
    clock.advance(MINUTE);
    failed_round(&mut conn, &pin, clock.now());
    clock.advance(10.0 * MINUTE);
    post(&mut conn, &pin, Some(1), clock.now());
    clock.advance(STALL_SECONDS);
    assert!(file(&mut conn, clock.now()).unwrap().is_empty());
    clock.advance(MINUTE);
    assert_eq!(file(&mut conn, clock.now()).unwrap().len(), 1);
    let body = stall_tickets(&conn, clock.now())[0].body.clone();
    assert!(body.contains("last posted the verdicts it had"), "{body}");

    // It posts again, and the ticket closes.
    clock.advance(MINUTE);
    post(&mut conn, &pin, None, clock.now());
    let closed = clearing::close_cleared(&mut conn, clock.now()).unwrap();
    assert_eq!(closed.len(), 1);
}

/// When every required check is answered and the only missing listings are recorded in
/// `failed_listings`, the verifier has nothing left to run on this generation; it waits for a
/// train repair, not a verdict-stall escalation.
#[test]
fn a_platform_with_only_failed_listings_left_is_not_a_verdict_stall() {
    let (mut conn, clock, pin) = verifying();
    let evidence = Evidence {
        pin: pin.clone(),
        platform: Os::Linux,
        policy_hash: InputHash::new("c".repeat(64)).unwrap(),
        listing_complete: false,
        required: (0..4).map(key).collect(),
        passed: (0..4).map(key).collect(),
        failed: Vec::new(),
        dropped_witnesses: Vec::new(),
        deferred: Vec::new(),
        incomplete: Vec::new(),
        failed_listings: vec![CheckName::new("other:listing").unwrap()],
        listing_failures: std::collections::BTreeMap::new(),
    };
    write(&mut conn, |tx| {
        let operation = TrainOp::Verify(Os::Linux);
        let lease = train::claim(
            tx,
            &pin,
            &operation,
            &writer(),
            clock.now(),
            clock.now().plus_seconds(60.0),
        )
        .unwrap();
        train::save_evidence(tx, &lease, &evidence, clock.now()).unwrap();
    });
    clock.advance(STALL_SECONDS + 2.0 * MINUTE);
    failed_round(&mut conn, &pin, clock.now());
    assert!(file(&mut conn, clock.now()).unwrap().is_empty());
}

#[test]
fn a_stall_behind_a_conflicting_exclusion_names_it_and_its_owner() {
    let (mut conn, clock, pin) = verifying();
    report(&mut conn, &pin, 1, clock.now());
    failed_round(&mut conn, &pin, clock.now().plus_seconds(2.0 * MINUTE));
    let mut record = train::status(&conn).unwrap().active.unwrap();
    record.exclusion_conflict = Some(ExclusionConflict {
        source: sha("cccc"),
        head: pin.head.clone(),
        owner: "TOWN".parse().unwrap(),
        reason: "src/a conflicts".into(),
        recheck: None,
    });
    conn.execute(
        "UPDATE train_records SET record_json=?1 WHERE id=(SELECT max(id) FROM train_records)",
        [serde_json::to_string(&record).unwrap()],
    )
    .unwrap();
    let now = clock.now().plus_seconds(32.0 * MINUTE);
    file(&mut conn, now).unwrap();
    let body = stall_tickets(&conn, now).remove(0).body;
    assert!(body.contains("src/a conflicts"), "{body}");
    assert!(body.contains("TOWN owns its repair"), "{body}");
    assert!(
        body.contains("ignite train nominate cccc <receipt> --owner TOWN"),
        "{body}"
    );
    assert!(!body.contains("daemon log"), "{body}");
}

#[test]
fn a_stall_during_a_recheck_names_the_platform_and_asks_for_no_nomination() {
    let conflict = ExclusionConflict {
        source: sha("cccc"),
        head: sha("bbbb"),
        owner: "TOWN".parse().unwrap(),
        reason: "src/a conflicts".into(),
        recheck: Some(ignite_core::tipround::shared::train::Recheck {
            waiting: std::collections::BTreeMap::from([(Os::Windows, vec![key(0)])]),
            passed: Vec::new(),
            problems: Vec::new(),
            until: Timestamp::EPOCH,
        }),
    };
    let text = conflict_instructions(&conflict);
    assert!(text.contains("waits for them on windows"), "{text}");
    assert!(!text.contains("nominate"), "{text}");
}
