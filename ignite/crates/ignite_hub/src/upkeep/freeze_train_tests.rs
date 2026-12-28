use std::collections::BTreeMap;

use ignite_core::config::{Candidate, Os};
use ignite_core::ids::{Commit, MachineId};
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{
    Action, BranchDisposition, Disposition, Mutation, Operation as TrainOp, Phase, Pin, Record,
    Request, Settings, VERSION,
};
use ignite_core::tipround::shared::{Command, Policy};
use ignite_store::hub::{candidate_round, train};
use rusqlite::{Transaction, TransactionBehavior};

use super::*;
use crate::upkeep::{Upkeep, clearing, justiciar};

const TWELVE_HOURS: f64 = 12.0 * 3600.0;

fn sha(text: &str) -> Commit {
    text.parse().unwrap()
}

fn writer() -> MachineId {
    "m-1".parse().unwrap()
}

fn write_transaction(conn: &mut Connection) -> Transaction<'_> {
    conn.transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap()
}

fn enable(conn: &Connection, now: Timestamp) {
    conn.execute(
        "INSERT INTO machines(id, name, os, cores, memory_mb, version, last_seen)
         VALUES ('m-1', 'verifier', 'linux', 8, 8192, 'x', ?1)",
        [now.to_string()],
    )
    .unwrap();
    conn.execute(
        "UPDATE machines SET train_version=?1",
        [ignite_core::tipround::shared::train::VERSION],
    )
    .unwrap();
    candidate_round::publish(
        conn,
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
}

fn poll(conn: &mut Connection, master: &str, history: &[&str], now: Timestamp) -> Record {
    snapshot(conn, master, history, now).unwrap()
}

fn snapshot(
    conn: &mut Connection,
    master: &str,
    history: &[&str],
    now: Timestamp,
) -> Option<Record> {
    let command = Command::Train(Box::new(Request {
        version: VERSION,
        action: Action::Poll {
            platform: Os::Linux,
            master: sha(master),
            staging: sha(history.last().copied().unwrap_or(master)),
            history: history.iter().map(|s| sha(s)).collect(),
            remote: None,
        },
    }));
    candidate_round::apply_by(conn, &writer(), &command, now)
        .unwrap()
        .train
        .unwrap()
        .status
        .active
}

fn claim(
    tx: &Transaction<'_>,
    pin: &Pin,
    operation: &TrainOp,
    now: Timestamp,
) -> ignite_core::tipround::shared::train::Lease {
    train::claim(tx, pin, operation, &writer(), now, now.plus_seconds(60.0)).unwrap()
}

fn observe(
    tx: &Transaction<'_>,
    pin: &Pin,
    operation: TrainOp,
    old: Option<&str>,
    head: &str,
    now: Timestamp,
) -> Record {
    let effect = Mutation {
        lease: claim(tx, pin, &operation, now),
        operation,
        expected_ref: old.map(sha),
        target: sha(head),
    };
    assert_eq!(train::intent(tx, &effect, now).unwrap(), train::Intent::New);
    assert_eq!(
        train::observe(tx, &effect.lease, &effect.id(), Some(&effect.target), now).unwrap(),
        train::Completion::Finalized
    );
    train::record(tx, pin.train).unwrap().unwrap()
}

fn phase(tx: &Transaction<'_>, pin: &Pin, phase: Phase, now: Timestamp) {
    let lease = claim(tx, pin, &TrainOp::Verify(Os::Linux), now);
    train::set_phase(tx, &lease, phase, now).unwrap();
}

fn reconcile(conn: &mut Connection, pin: &Pin, old: &str, head: &str, now: Timestamp) {
    let tx = write_transaction(conn);
    let operation = TrainOp::Reconcile;
    let effect = Mutation {
        lease: claim(&tx, pin, &operation, now),
        operation,
        expected_ref: Some(sha(old)),
        target: sha(head),
    };
    assert_eq!(
        train::intent(&tx, &effect, now).unwrap(),
        train::Intent::New
    );
    tx.commit().unwrap();
    let command = Command::Train(Box::new(Request {
        version: VERSION,
        action: Action::Observed {
            lease: effect.lease.clone(),
            effect: effect.id(),
            remote: Some(effect.target),
        },
    }));
    let reply = candidate_round::apply_by(conn, &writer(), &command, now).unwrap();
    assert!(reply.train.unwrap().status.active.is_none());
}

fn accept(conn: &Connection, receipt: &str, at: Timestamp) {
    candidate_round::accept(conn, &sha(receipt), at, false).unwrap();
}

fn rules() -> Rules {
    Rules {
        freeze_after_hours: 12.0,
        ..Rules::default()
    }
}

/// The train's verifier reports in.
fn heartbeat(conn: &Connection, now: Timestamp) {
    conn.execute("UPDATE machines SET last_seen=?1", [now.to_string()])
        .unwrap();
}

fn pass(conn: &mut Connection, clock: &FakeClock) -> freeze::FreezeReport {
    freeze::pass(conn, &rules(), clock.now()).unwrap()
}

fn register_repair(tx: &Transaction<'_>, first: &Pin, owner: &TicketId) {
    use train::repairs::{Cause, Repair, Sighting};
    train::repairs::save(
        tx,
        first.train,
        owner,
        &Repair {
            cause: Cause::Infrastructure(Os::Linux),
            landing: None,
            original_authors: BTreeMap::new(),
            evidence: vec![Sighting {
                pin: first.clone(),
                platform: Os::Linux,
                result: None,
                attribution: None,
                infrastructure: Some("The verifier cannot read its check results.".into()),
                no_verdict: false,
                listing_output: None,
            }],
            staging_since: None,
        },
    )
    .unwrap();
}

fn defer_and_promote(conn: &mut Connection, pin: &Pin, owner: &TicketId, now: Timestamp) -> Pin {
    let tx = write_transaction(conn);
    phase(&tx, pin, Phase::Repairing, now);
    // One train undo removes both receipts. Its journal entry names the culprit.
    for source in [sha("bbbb"), sha("bbbc")] {
        let lease = claim(&tx, pin, &TrainOp::RevertTrain(source.clone()), now);
        train::save_disposition(
            &tx,
            &lease,
            &Disposition {
                pin: pin.clone(),
                source,
                train: BranchDisposition::Removed(sha("dddd")),
                staging: BranchDisposition::Retained,
                owner: owner.clone(),
                evidence: Vec::new(),
                verified_replacement: None,
            },
            true,
            now,
        )
        .unwrap();
    }
    let revert = TrainOp::RevertTrain(sha("bbbb"));
    let repaired = observe(&tx, pin, revert, Some("bbbc"), "dddd", now).pin;
    phase(&tx, &repaired, Phase::Promoting, now);
    observe(&tx, &repaired, TrainOp::Promote, Some("aaaa"), "dddd", now);
    tx.commit().unwrap();
    repaired
}

/// A train that waits for an offline verifier still freezes landings once its oldest receipt
/// has waited twelve hours. An earlier hub held the freeze off while a verifier in the train's
/// roster was offline, so a receipt could wait past the twelve-hour backstop with only a
/// postmortem filed. Neither the verifier's heartbeat nor a hub restart restarts the clock,
/// and the verifier's return does not end the freeze before the cohort reconciles.
#[test]
fn train_freeze_starts_at_twelve_hours_while_a_verifier_is_offline() {
    let clock = start();
    let dir = ignite_core::test_files::temp_dir();
    let path = dir.join("train-offline-freeze.db");
    let mut conn = hub::open(&path).unwrap();
    enable(&conn, clock.now());
    accept(&conn, "bbbb", clock.now());
    let first = poll(&mut conn, "aaaa", &["bbbb"], clock.now()).pin;
    let tx = write_transaction(&mut conn);
    observe(&tx, &first, TrainOp::Cut, None, "bbbb", clock.now());
    tx.commit().unwrap();

    // The verifier reports halfway through, then goes off for the evening.
    clock.advance(TWELVE_HOURS / 2.0);
    heartbeat(&conn, clock.now());
    clock.advance(TWELVE_HOURS / 2.0 - 1.0);
    drop(conn);
    let mut conn = hub::open(&path).unwrap();
    let early = pass(&mut conn, &clock);
    assert!(!early.frozen);
    assert!(early.filed.is_empty());
    assert!(in_force(&conn, &clock).is_none());

    clock.advance(1.0);
    let frozen = pass(&mut conn, &clock);
    assert!(frozen.frozen);
    assert_eq!(frozen.filed.len(), 2);
    assert!(in_force(&conn, &clock).is_some());

    // Later passes, a restart and the verifier's return renew the same freeze.
    let again = pass(&mut conn, &clock);
    assert!(!again.frozen && !again.lifted);
    assert!(again.filed.is_empty());
    clock.advance(3600.0);
    drop(conn);
    let mut conn = hub::open(&path).unwrap();
    heartbeat(&conn, clock.now());
    let returned = pass(&mut conn, &clock);
    assert!(!returned.frozen && !returned.lifted);
    assert!(returned.filed.is_empty());
    assert!(in_force(&conn, &clock).is_some());

    let tx = write_transaction(&mut conn);
    phase(&tx, &first, Phase::Promoting, clock.now());
    observe(
        &tx,
        &first,
        TrainOp::Promote,
        Some("aaaa"),
        "bbbb",
        clock.now(),
    );
    tx.commit().unwrap();
    // Promotion alone does not end the freeze: the cohort must reconcile first.
    assert!(!pass(&mut conn, &clock).lifted);
    reconcile(&mut conn, &first, "bbbb", "bbbb", clock.now());
    assert!(pass(&mut conn, &clock).lifted);
    assert!(in_force(&conn, &clock).is_none());
    drop(conn);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn train_freeze_waits_only_for_the_receipts_overdue_when_it_froze() {
    let clock = start();
    let dir = ignite_core::test_files::temp_dir();
    let path = dir.join("train-freeze.db");
    let mut conn = hub::open(&path).unwrap();
    enable(&conn, clock.now());
    let owner = id(&labelled(&mut conn, &clock, train::repairs::LABEL));
    accept(&conn, "bbbb", clock.now());
    accept(&conn, "bbbc", clock.now());
    let first = poll(&mut conn, "aaaa", &["bbbb", "bbbc"], clock.now()).pin;
    let tx = write_transaction(&mut conn);
    observe(&tx, &first, TrainOp::Cut, None, "bbbc", clock.now());
    register_repair(&tx, &first, &owner);
    tx.commit().unwrap();

    clock.advance(TWELVE_HOURS - 1.0);
    accept(&conn, "cccc", clock.now());
    // A retry of the first receipt must retain the time it was first accepted.
    accept(&conn, "bbbb", clock.now());
    drop(conn);
    let mut conn = hub::open(&path).unwrap();
    heartbeat(&conn, clock.now());
    assert!(!pass(&mut conn, &clock).frozen);
    // An open repair already owns this overdue train.
    let upkeep = Upkeep::new(None).unwrap();
    assert!(
        upkeep
            .incident_pass(&mut conn, clock.now())
            .unwrap()
            .iter()
            .all(|change| change.ticket == owner.as_str())
    );
    assert!(
        justiciar::master_lag(&mut conn, clock.now())
            .unwrap()
            .is_empty()
    );
    assert_eq!(ticket(&conn, owner.as_str()).status, Status::Open);
    clock.advance(1.0);
    assert!(pass(&mut conn, &clock).frozen);
    let emergency = in_force(&conn, &clock).unwrap();
    assert!(!emergency.refuses_landing(None, Some(&owner)));
    assert!(emergency.refuses_landing(None, Some(&id("TOTHER"))));
    assert_eq!(
        poll(&mut conn, "aaaa", &["bbbb", "bbbc", "cccc"], clock.now()).pin,
        first
    );
    assert_eq!(train::groups(&conn, first.train).unwrap().len(), 2);

    let repaired = defer_and_promote(&mut conn, &first, &owner, clock.now());
    assert_eq!(
        train::safety::oldest(&conn, false).unwrap().unwrap().commit,
        sha("cccc")
    );
    assert_eq!(
        train::safety::oldest(&conn, true).unwrap().unwrap().commit,
        sha("bbbb")
    );
    assert!(!pass(&mut conn, &clock).lifted);

    // The younger receipt had waited one second short of the threshold when landings froze,
    // so it is not in the frozen cohort: reconciling the overdue receipts lifts the freeze
    // while it still waits for the next train.
    reconcile(&mut conn, &repaired, "cccc", "eeee", clock.now());
    assert!(pass(&mut conn, &clock).lifted);
    assert!(in_force(&conn, &clock).is_none());
    assert_eq!(
        train::safety::oldest(&conn, false).unwrap().unwrap().commit,
        sha("cccc")
    );

    // Once it is overdue in turn, it declares a freeze of its own. It had waited one second
    // when the freeze lifted.
    clock.advance(TWELVE_HOURS - 2.0);
    assert!(!pass(&mut conn, &clock).frozen);
    clock.advance(1.0);
    assert!(pass(&mut conn, &clock).frozen);
    drop(conn);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn train_catch_up_preserves_a_separate_manual_stop() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    enable(&conn, clock.now());
    accept(&conn, "bbbb", clock.now());
    let pin = poll(&mut conn, "aaaa", &["bbbb"], clock.now()).pin;
    clock.advance(TWELVE_HOURS);
    let freeze = freeze::pass(&mut conn, &rules(), clock.now()).unwrap();
    assert!(freeze.frozen);
    let manual = Emergency {
        ticket: id(&labelled(&mut conn, &clock, "incident")),
        session: "local_i".parse().unwrap(),
        machine: writer(),
        declared_at: clock.now(),
        renewed_at: clock.now(),
        scope: EmergencyScope::All,
        allowed: Vec::new(),
        until_master_holds: None,
    };
    emergency::impose(&conn, &manual).unwrap();
    let tx = write_transaction(&mut conn);
    observe(&tx, &pin, TrainOp::Cut, None, "bbbb", clock.now());
    phase(&tx, &pin, Phase::Promoting, clock.now());
    observe(
        &tx,
        &pin,
        TrainOp::Promote,
        Some("aaaa"),
        "bbbb",
        clock.now(),
    );
    observe(
        &tx,
        &pin,
        TrainOp::Reconcile,
        Some("bbbb"),
        "bbbb",
        clock.now(),
    );
    tx.commit().unwrap();
    assert!(
        !freeze::pass(&mut conn, &rules(), clock.now())
            .unwrap()
            .lifted
    );
    assert_eq!(in_force(&conn, &clock), Some(manual));
    assert_eq!(
        ticket(&conn, &freeze.filed[0].ticket).status,
        Status::Closed
    );
}

fn promote_first(conn: &mut Connection, pin: &Pin, now: Timestamp) {
    let tx = write_transaction(conn);
    observe(&tx, pin, TrainOp::Cut, None, "bbbb", now);
    phase(&tx, pin, Phase::Promoting, now);
    observe(&tx, pin, TrainOp::Promote, Some("aaaa"), "bbbb", now);
    tx.commit().unwrap();
}

/// A repair shipped on the first train, but its staging adaptation still blocks the second.
/// The freeze must let that ticket land even though the first train owns its disposition.
#[test]
fn train_freeze_allows_an_adaptation_owed_from_an_earlier_train() {
    use ignite_core::protocol::tickets::TRAIN_ADAPTATION_LABEL;

    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    enable(&conn, clock.now());
    let owner = id(&labelled(&mut conn, &clock, train::repairs::LABEL));
    let adaptation = id(&labelled(&mut conn, &clock, TRAIN_ADAPTATION_LABEL));
    let unrelated = id(&labelled(&mut conn, &clock, TRAIN_ADAPTATION_LABEL));
    accept(&conn, "bbbb", clock.now());
    let first = poll(&mut conn, "aaaa", &["bbbb"], clock.now()).pin;
    promote_first(&mut conn, &first, clock.now());
    let repair = Disposition {
        pin: first.clone(),
        source: sha("bbbb"),
        owner,
        train: BranchDisposition::Applied(sha("bbbb")),
        staging: BranchDisposition::Adaptation(adaptation.clone()),
        evidence: Vec::new(),
        verified_replacement: None,
    };
    conn.execute(
        "INSERT INTO train_dispositions(train, source, excluded, disposition_json)
         VALUES (?1, 'bbbb', 0, ?2)",
        params![
            i64::try_from(first.train.0).unwrap(),
            serde_json::to_string(&repair).unwrap(),
        ],
    )
    .unwrap();
    accept(&conn, "cccc", clock.now());
    clock.advance(3.0 * 3600.0);
    heartbeat(&conn, clock.now());
    reconcile(&mut conn, &first, "cccc", "cccc", clock.now());
    let second = poll(&mut conn, "bbbb", &["cccc"], clock.now());
    assert_eq!(second.owed[0].ticket, adaptation);

    clock.advance(TWELVE_HOURS);
    heartbeat(&conn, clock.now());
    assert!(pass(&mut conn, &clock).frozen);
    let check = |conn: &Connection| {
        let emergency = in_force(conn, &clock).unwrap();
        assert!(!emergency.refuses_landing(None, Some(&adaptation)));
        assert!(emergency.refuses_landing(None, Some(&unrelated)));
    };
    check(&conn);
    clock.advance(60.0);
    pass(&mut conn, &clock);
    check(&conn);
}

#[test]
fn a_boundary_while_busy_becomes_available_only_after_reconciliation() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    enable(&conn, clock.now());
    accept(&conn, "bbbb", clock.now());
    let pin = poll(&mut conn, "aaaa", &["bbbb"], clock.now()).pin;
    clock.advance(3600.0);
    accept(&conn, "cccc", clock.now());
    // The 6 AM Pacific slot passed while the first train was busy.
    clock.advance(2.0 * 3600.0);
    assert_eq!(
        poll(&mut conn, "aaaa", &["bbbb", "cccc"], clock.now()).pin,
        pin
    );
    assert!(!justiciar::master_lagging(&conn, clock.now()).unwrap());
    promote_first(&mut conn, &pin, clock.now());
    reconcile(&mut conn, &pin, "cccc", "cccc", clock.now());
    assert!(!justiciar::master_lagging(&conn, clock.now()).unwrap());
    clock.advance(ignite_store::hub::incidents::STALE);
    let filed = justiciar::master_lag(&mut conn, clock.now()).unwrap();
    assert_eq!(filed.len(), 1);
    let late = ticket(&conn, &filed[0].ticket);
    assert!(late.title.contains("train 2"));
    assert!(late.body.contains("cccc"));
    assert!(late.body.contains("6:00 AM Pacific"));
}

#[test]
fn missed_cut_keeps_one_owner_through_restart_late_cut_and_reconciliation() {
    let clock = start();
    let path = ignite_core::test_files::temp_dir().join("missed-cut.db");
    let mut conn = hub::open(&path).unwrap();
    let upkeep = Upkeep::new(None).unwrap();
    // Before activation the hub cannot tell whether this old receipt is on staging.
    accept(&conn, "aaaa", clock.now());
    enable(&conn, clock.now());
    clock.advance(2.0 * 3600.0);
    // The empty poll handled 6 AM Pacific. A receipt accepted in the very
    // same clock tick must wait until noon.
    assert!(snapshot(&mut conn, "aaaa", &[], clock.now()).is_none());
    accept(&conn, "bbbb", clock.now());
    clock.advance(6.0 * 3600.0 + ignite_store::hub::incidents::STALE - 1.0);
    assert!(!justiciar::master_lagging(&conn, clock.now()).unwrap());
    assert!(
        justiciar::master_lag(&mut conn, clock.now())
            .unwrap()
            .is_empty()
    );
    drop(conn);

    clock.advance(1.0);
    let mut conn = hub::open(&path).unwrap();
    assert!(justiciar::master_lagging(&conn, clock.now()).unwrap());
    let filed = justiciar::master_lag(&mut conn, clock.now()).unwrap();
    assert_eq!(filed.len(), 1);
    let owner = &filed[0].ticket;
    let alert = ticket(&conn, owner);
    assert!(alert.body.contains("bbbb"));
    assert!(alert.body.contains("12:00 PM Pacific"));
    assert!(justiciar::holds_open(&conn, owner).unwrap());
    assert!(!justiciar::parked_master_lag(&conn, &alert, clock.now()).unwrap());
    drop(conn);

    let mut conn = hub::open(&path).unwrap();
    let repeated = justiciar::master_lag(&mut conn, clock.now()).unwrap();
    assert_eq!(repeated[0].ticket, *owner);
    assert_eq!(repeated[0].change, Change::Unchanged);
    let pin = poll(&mut conn, "aaaa", &["bbbb"], clock.now()).pin;
    assert!(justiciar::parked_master_lag(&conn, &alert, clock.now()).unwrap());
    assert!(!pass(&mut conn, &clock).frozen);
    clock.advance(6.0 * 3600.0);
    let escalated = upkeep.incident_pass(&mut conn, clock.now()).unwrap();
    assert_eq!(escalated.len(), 1);
    assert_eq!(escalated[0].ticket, *owner);
    assert_eq!(escalated[0].change, Change::Commented);
    assert!(!justiciar::parked_master_lag(&conn, &alert, clock.now()).unwrap());
    assert!(
        justiciar::master_lag(&mut conn, clock.now())
            .unwrap()
            .is_empty()
    );

    let freeze = pass(&mut conn, &clock);
    assert!(freeze.frozen);
    assert!(justiciar::parked_master_lag(&conn, &alert, clock.now()).unwrap());
    accept(&conn, "cccc", clock.now());
    promote_first(&mut conn, &pin, clock.now());
    assert!(justiciar::holds_open(&conn, owner).unwrap());
    clearing::close_cleared(&mut conn, clock.now()).unwrap();
    assert_eq!(ticket(&conn, owner).status, Status::Open);
    assert!(!pass(&mut conn, &clock).lifted);

    reconcile(&mut conn, &pin, "cccc", "cccc", clock.now());
    assert!(!justiciar::holds_open(&conn, owner).unwrap());
    clearing::close_cleared(&mut conn, clock.now()).unwrap();
    assert_eq!(ticket(&conn, owner).status, Status::Closed);
    assert!(pass(&mut conn, &clock).lifted);
    assert!(!justiciar::master_lagging(&conn, clock.now()).unwrap());
    assert_eq!(
        train::safety::oldest(&conn, false).unwrap().unwrap().commit,
        sha("cccc")
    );
    drop(conn);
    std::fs::remove_file(path).unwrap();
}

fn exclude_with_closed_owner_and_promote(
    conn: &mut Connection,
    clock: &FakeClock,
    owner: &TicketId,
) {
    accept(conn, "bbbb", clock.now());
    accept(conn, "bbbc", clock.now());
    let first = poll(conn, "aaaa", &["bbbb", "bbbc"], clock.now()).pin;
    let tx = write_transaction(conn);
    observe(&tx, &first, TrainOp::Cut, None, "bbbc", clock.now());
    phase(&tx, &first, Phase::Repairing, clock.now());
    let lease = claim(&tx, &first, &TrainOp::RevertTrain(sha("bbbb")), clock.now());
    train::save_disposition(
        &tx,
        &lease,
        &Disposition {
            pin: first.clone(),
            source: sha("bbbb"),
            train: BranchDisposition::Removed(sha("dddd")),
            staging: BranchDisposition::Retained,
            owner: owner.clone(),
            evidence: Vec::new(),
            verified_replacement: None,
        },
        true,
        clock.now(),
    )
    .unwrap();
    let repaired = observe(
        &tx,
        &first,
        TrainOp::RevertTrain(sha("bbbb")),
        Some("bbbc"),
        "dddd",
        clock.now(),
    )
    .pin;
    tx.commit().unwrap();

    // The owner ticket closes before Train 1 promotes, so confirmed_exclusion rejects it.
    conn.execute(
        "UPDATE tickets SET status = 'closed' WHERE id = ?1",
        [owner.as_str()],
    )
    .unwrap();

    clock.advance(7.0 * 3600.0);
    heartbeat(conn, clock.now());
    let tx = write_transaction(conn);
    phase(&tx, &repaired, Phase::Promoting, clock.now());
    observe(
        &tx,
        &repaired,
        TrainOp::Promote,
        Some("aaaa"),
        "dddd",
        clock.now(),
    );
    tx.commit().unwrap();
    reconcile(conn, &repaired, "bbbc", "eeee", clock.now());
}

/// Reproduces the December 19, 2026 sequence: a receipt is excluded by a train whose repair
/// owner closes before promotion, so `confirmed_exclusion` leaves the receipt pending while
/// the train promotes and the next train cuts on schedule. Reaching `freeze_after_hours` must
/// file a P0 justiciar ticket for the excluded receipt without freezing landings, and must not
/// keep a later real freeze from lifting once unexcluded work ships.
#[test]
fn excluded_receipt_with_closed_owner_files_justiciar_without_freezing() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    enable(&conn, clock.now());
    let owner = id(&labelled(&mut conn, &clock, train::repairs::LABEL));
    exclude_with_closed_owner_and_promote(&mut conn, &clock, &owner);
    // `bbbb` is still train_pending = 1 because its owner was closed at promotion.
    assert_eq!(
        train::safety::oldest(&conn, false).unwrap().unwrap().commit,
        sha("bbbb")
    );

    // `ffff` lands before the next 6-hour boundary, and Train 2 cuts on schedule after it.
    accept(&conn, "ffff", clock.now());
    clock.advance(3.0 * 3600.0);
    heartbeat(&conn, clock.now());
    let second = poll(&mut conn, "dddd", &["eeee", "ffff"], clock.now()).pin;
    let tx = write_transaction(&mut conn);
    observe(&tx, &second, TrainOp::Cut, None, "ffff", clock.now());
    tx.commit().unwrap();

    // At 12 hours from `bbbb`'s acceptance, Train 2 is only 2 hours old and `ffff` has only
    // waited 5 hours: no freeze!
    clock.advance(2.0 * 3600.0);
    heartbeat(&conn, clock.now());
    let report = pass(&mut conn, &clock);
    assert!(!report.frozen);
    assert!(in_force(&conn, &clock).is_none());
    assert_eq!(report.filed.len(), 1);
    assert_eq!(report.filed[0].change, Change::Created);
    let alert = ticket(&conn, &report.filed[0].ticket);
    assert_eq!(alert.priority, 0);
    assert!(alert.labels.iter().any(|l| l == "justiciar"));
    assert!(alert.body.contains("bbbb"));
    assert!(alert.body.contains(owner.as_str()));

    // Repeating upkeep does not freeze or file a duplicate ticket.
    let again = pass(&mut conn, &clock);
    assert!(!again.frozen);
    assert!(in_force(&conn, &clock).is_none());
    assert_eq!(again.filed.len(), 1);
    assert_eq!(again.filed[0].ticket, report.filed[0].ticket);
    assert_eq!(again.filed[0].change, Change::Unchanged);

    // Once `ffff` has waited 12 hours (7 hours later) without Train 2 shipping, landings freeze
    // — and lift once Train 2 ships `ffff` and reconciles, even though `bbbb` is still stuck on
    // its orphaned exclusion.
    clock.advance(7.0 * 3600.0);
    heartbeat(&conn, clock.now());
    let frozen = pass(&mut conn, &clock);
    assert!(frozen.frozen);
    assert!(in_force(&conn, &clock).is_some());

    let tx = write_transaction(&mut conn);
    phase(&tx, &second, Phase::Promoting, clock.now());
    observe(
        &tx,
        &second,
        TrainOp::Promote,
        Some("dddd"),
        "ffff",
        clock.now(),
    );
    tx.commit().unwrap();
    reconcile(&mut conn, &second, "ffff", "ffff", clock.now());
    assert!(pass(&mut conn, &clock).lifted);
    assert!(in_force(&conn, &clock).is_none());

    // Once the excluded receipt is finally cleared, clearing closes the P0 justiciar ticket.
    conn.execute(
        "UPDATE candidate_receipts SET train_pending = 0 WHERE commit_sha = 'bbbb'",
        [],
    )
    .unwrap();
    clearing::close_cleared(&mut conn, clock.now()).unwrap();
    clock.advance(clearing::HOLD_SECONDS + 1.0);
    clearing::close_cleared(&mut conn, clock.now()).unwrap();
    assert_eq!(
        ticket(&conn, &report.filed[0].ticket).status,
        Status::Closed
    );
}
