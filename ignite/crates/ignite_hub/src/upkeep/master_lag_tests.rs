//! Tests for six-hour master-lag escalation during regression chains and keeping master-lag
//! tickets open until `master` catches up.

use rusqlite::{TransactionBehavior, params};

use ignite_core::config::Os;
use ignite_core::fakes::FakeClock;
use ignite_core::ids::{CheckName, Commit, InputHash, MachineId};
use ignite_core::protocol::hub::{ResultKey, TipFailure, TipState, TipVerified};
use ignite_core::protocol::tickets::{Status, TicketType};
use ignite_core::traits::Clock;
use ignite_store::hub::{self, tickets, tips};

use super::clearing;
use super::filing::Change;
use super::freeze::FREEZE_SECONDS;
use super::justiciar::{self, LABEL, MASTER_LAG_SECONDS, MASTER_LAG_SUBJECT};
use super::signature::Signature;
use super::tests::{apply, create, start};

fn landing(conn: &mut rusqlite::Connection, clock: &FakeClock) -> String {
    let landed = apply(
        conn,
        vec![create("work", TicketType::Task, None, &[])],
        clock.now(),
    );
    conn.execute(
        "UPDATE tickets SET landed_at = ?1 WHERE id = ?2",
        params![clock.now().to_string(), landed[0]],
    )
    .unwrap();
    landed[0].clone()
}

fn file_regression(
    conn: &mut rusqlite::Connection,
    clock: &FakeClock,
    check: &str,
    first_bad: &str,
) -> String {
    let ids = apply(
        conn,
        vec![create(
            &format!("{check} fails"),
            TicketType::Bug,
            None,
            &[],
        )],
        clock.now(),
    );
    conn.execute(
        "INSERT INTO regressions (check_name, ticket, first_bad, last_good, state)
         VALUES (?1, ?2, ?3, '0000001', 'open')",
        params![check, ids[0], first_bad],
    )
    .unwrap();
    ids[0].clone()
}

fn record_failed_tip(
    conn: &mut rusqlite::Connection,
    clock: &FakeClock,
    commit: &str,
    check: &str,
) {
    let commit_id = Commit::new(commit).unwrap();
    tips::seen(conn, commit, clock.now()).unwrap();
    let failure = TipFailure {
        checks: vec![ResultKey {
            check: CheckName::new(check).unwrap(),
            hash: InputHash::new("a".repeat(64)).unwrap(),
            platform: Some(Os::Macos),
        }],
        unverified_commits: vec![commit_id.clone()],
    };
    tips::verified(
        conn,
        &TipVerified {
            commit: commit_id,
            machine: MachineId::new("m-1").unwrap(),
            state: TipState::Failed,
            regression_passes: None,
            regression_absences: None,
            regression_listed: None,
            failed_descendant: None,
            failure: Some(failure),
        },
        clock.now(),
    )
    .unwrap();
}

fn master_lag_ticket_id(conn: &rusqlite::Connection) -> Option<String> {
    let key = Signature::of_subject(MASTER_LAG_SUBJECT, LABEL).key();
    conn.query_row(
        "SELECT id FROM tickets
         WHERE json_extract(metadata, '$.ignite_signature') = ?1 AND status != 'closed'
         ORDER BY created_at DESC, id DESC LIMIT 1",
        [key],
        |row| row.get(0),
    )
    .ok()
}

#[test]
fn a_three_hour_stall_with_an_open_regression_only_comments() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    landing(&mut conn, &clock);
    clock.advance(3.0 * 3600.0);
    let regression = file_regression(&mut conn, &clock, "rust:alpha", "aaaa111");

    let filed = justiciar::master_lag(&mut conn, clock.now()).unwrap();
    assert_eq!(filed.len(), 1);
    assert_eq!(filed[0].ticket, regression);
    assert_eq!(filed[0].change, Change::Commented);
    assert_eq!(master_lag_ticket_id(&conn), None);
}

#[test]
fn a_seven_hour_stall_with_an_open_regression_files_master_lag_with_failed_tip_chain() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let stuck_landing = landing(&mut conn, &clock);

    clock.advance(3600.0);
    let first_regression = file_regression(&mut conn, &clock, "rust:alpha", "aaaa111");
    record_failed_tip(&mut conn, &clock, "aaaa111", "rust:alpha");
    conn.execute(
        "UPDATE tickets SET status = 'closed', closed_at = ?1, landed_at = ?1 WHERE id = ?2",
        params![clock.now().to_string(), first_regression],
    )
    .unwrap();

    clock.advance(3.0 * 3600.0);
    let second_regression = file_regression(&mut conn, &clock, "rust:beta", "bbbb222");
    record_failed_tip(&mut conn, &clock, "bbbb222", "rust:beta");

    // Advance to 7 hours total lag while `second_regression` is open and actively claimed.
    clock.advance(3.0 * 3600.0);
    conn.execute(
        "UPDATE tickets SET status = 'in_progress', assignee = 'w1', updated_at = ?1 WHERE id = ?2",
        params![clock.now().to_string(), second_regression],
    )
    .unwrap();

    let filed = justiciar::master_lag(&mut conn, clock.now()).unwrap();
    let lag_id = master_lag_ticket_id(&conn).expect("seven-hour stall must file master-lag");
    assert!(
        filed
            .iter()
            .any(|entry| entry.ticket == lag_id && entry.change == Change::Created),
        "{filed:?}"
    );
    let lag = tickets::load(&conn, &lag_id).unwrap().unwrap();
    assert!(lag.body.contains(&stuck_landing), "{}", lag.body);
    assert!(lag.body.contains("aaaa111"), "{}", lag.body);
    assert!(lag.body.contains("bbbb222"), "{}", lag.body);
    assert!(lag.body.contains("rust:alpha"), "{}", lag.body);
    assert!(lag.body.contains("rust:beta"), "{}", lag.body);
    assert!(lag.body.contains(&first_regression), "{}", lag.body);
    assert!(lag.body.contains(&second_regression), "{}", lag.body);
}

#[test]
fn a_six_hour_stall_files_master_lag_even_while_a_regression_fix_awaits_verification() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    landing(&mut conn, &clock);

    clock.advance(FREEZE_SECONDS + 60.0);
    let regression = file_regression(&mut conn, &clock, "rust:gamma", "cccc333");
    record_failed_tip(&mut conn, &clock, "cccc333", "rust:gamma");
    conn.execute(
        "UPDATE tickets SET status = 'closed', closed_at = ?1, landed_at = ?1 WHERE id = ?2",
        params![clock.now().to_string(), regression],
    )
    .unwrap();

    clock.advance(30.0);
    let filed = justiciar::master_lag(&mut conn, clock.now()).unwrap();
    let lag_id = master_lag_ticket_id(&conn).expect("six-hour stall must bypass verification wait");
    assert!(
        filed
            .iter()
            .any(|entry| entry.ticket == lag_id && entry.change == Change::Created),
        "{filed:?}"
    );
}

#[test]
fn held_open_master_lag_ticket_closes_once_master_holds_its_landing() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let stuck_landing = landing(&mut conn, &clock);

    clock.advance(MASTER_LAG_SECONDS + 60.0);
    let filed = justiciar::master_lag(&mut conn, clock.now()).unwrap();
    let lag_id = filed[0].ticket.clone();
    assert!(justiciar::holds_open(&conn, &lag_id).unwrap());

    // Simulate a landing under the master-lag ticket that left it open and released.
    conn.execute(
        "UPDATE tickets SET status = 'open', assignee = NULL, landed_at = ?1 WHERE id = ?2",
        params![clock.now().to_string(), lag_id],
    )
    .unwrap();
    assert!(
        clearing::close_cleared(&mut conn, clock.now())
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        tickets::load(&conn, &lag_id).unwrap().unwrap().status,
        Status::Open
    );

    // Once `master` verifies past the named landing, upkeep closes the held-open ticket.
    clock.advance(60.0);
    tips::seen(&conn, "dddd444", clock.now()).unwrap();
    conn.execute(
        "UPDATE tips SET state = 'verified', verified = ?1 WHERE commit_sha = 'dddd444'",
        [clock.now().to_string()],
    )
    .unwrap();
    assert!(!justiciar::holds_open(&conn, &lag_id).unwrap());
    let closed = clearing::close_cleared(&mut conn, clock.now()).unwrap();
    assert_eq!(closed, vec![lag_id.clone()]);
    let loaded = tickets::load(&conn, &lag_id).unwrap().unwrap();
    assert_eq!(loaded.status, Status::Closed);
    assert!(
        loaded
            .close_reason
            .as_deref()
            .is_some_and(|reason| reason.contains(&stuck_landing)),
        "{:?}",
        loaded.close_reason
    );
}

#[test]
fn diagnosed_master_lag_ticket_closes_after_catch_up_without_a_fix_of_its_own() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let stuck_landing = landing(&mut conn, &clock);
    clock.advance(MASTER_LAG_SECONDS + 60.0);
    let lag = justiciar::master_lag(&mut conn, clock.now())
        .unwrap()
        .remove(0)
        .ticket;
    let ticket = tickets::load(&conn, &lag).unwrap().unwrap();
    let metadata = serde_json::json!({
        justiciar::DIAGNOSIS_KEY: justiciar::diagnose_release(&conn, &ticket, clock.now())
            .unwrap()
            .unwrap(),
    });
    conn.execute(
        "UPDATE tickets SET metadata = json_patch(metadata, ?1) WHERE id = ?2",
        params![metadata.to_string(), lag],
    )
    .unwrap();
    let ticket = tickets::load(&conn, &lag).unwrap().unwrap();
    assert!(!justiciar::parked_master_lag(&conn, &ticket, clock.now()).unwrap());
    assert!(
        clearing::close_cleared(&mut conn, clock.now())
            .unwrap()
            .is_empty()
    );

    clock.advance(60.0);
    tips::verified(
        &conn,
        &TipVerified {
            commit: "dddd444".parse().unwrap(),
            machine: "m-1".parse().unwrap(),
            state: TipState::Verified,
            regression_passes: None,
            regression_absences: None,
            regression_listed: None,
            failed_descendant: None,
            failure: None,
        },
        clock.now(),
    )
    .unwrap();
    assert!(justiciar::parked_master_lag(&conn, &ticket, clock.now()).unwrap());
    assert_eq!(
        clearing::close_cleared(&mut conn, clock.now()).unwrap(),
        vec![lag.clone()]
    );
    let closed = tickets::load(&conn, &lag).unwrap().unwrap();
    assert_eq!(closed.status, Status::Closed);
    assert!(closed.landed_at.is_none());
    assert!(closed.close_reason.unwrap().contains(&stuck_landing));
}

/// A stream of regressions, each fixed within two hours of the last, kept the wait for a fix to
/// be verified running for the whole of a six-hour stall, so no master-lag ticket was filed
/// before the landings freeze. Past four hours, the stall files one whatever the regressions do.
#[test]
fn a_chain_of_regression_fixes_stops_holding_back_master_lag_after_four_hours() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    landing(&mut conn, &clock);

    let commits = ["aaaa111", "bbbb222", "cccc333", "dddd444"];
    for (n, commit) in commits.iter().enumerate() {
        clock.advance(3600.0);
        let check = format!("rust:check{n}");
        let regression = file_regression(&mut conn, &clock, &check, commit);
        record_failed_tip(&mut conn, &clock, commit, &check);
        clock.advance(60.0);
        conn.execute(
            "UPDATE tickets SET status = 'closed', closed_at = ?1, landed_at = ?1 WHERE id = ?2",
            params![clock.now().to_string(), regression],
        )
        .unwrap();
        conn.execute(
            "UPDATE regressions SET state = 'closed' WHERE ticket = ?1",
            [&regression],
        )
        .unwrap();
        let filed = justiciar::master_lag(&mut conn, clock.now()).unwrap();
        if n < 3 {
            assert_eq!(
                master_lag_ticket_id(&conn),
                None,
                "hour {}: {filed:?}",
                n + 1
            );
        }
    }
    clock.advance(60.0);
    justiciar::master_lag(&mut conn, clock.now()).unwrap();
    let lag_id = master_lag_ticket_id(&conn).expect("a four-hour stall must file master-lag");
    let lag = tickets::load(&conn, &lag_id).unwrap().unwrap();
    assert!(lag.body.contains("dddd444"), "{}", lag.body);
}

#[test]
fn a_sighting_names_the_oldest_landing_master_does_not_hold() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    // An old landing that a verified tip already covers.
    let old = landing(&mut conn, &clock);
    clock.advance(600.0);
    tips::seen(&conn, "aaaa111", clock.now()).unwrap();
    clock.advance(600.0);
    conn.execute(
        "UPDATE tips SET state = 'verified', verified = ?1 WHERE commit_sha = 'aaaa111'",
        [clock.now().to_string()],
    )
    .unwrap();
    // A failed tip after it, then a newer landing that `master` lacks.
    clock.advance(600.0);
    record_failed_tip(&mut conn, &clock, "bbbb222", "rust:alpha");
    clock.advance(600.0);
    let new = landing(&mut conn, &clock);
    assert_ne!(old, new);
    clock.advance(MASTER_LAG_SECONDS + 60.0);

    let filed = justiciar::master_lag(&mut conn, clock.now()).unwrap();
    let ticket = tickets::load(&conn, &filed[0].ticket).unwrap().unwrap();
    let sighting = justiciar::latest_sighting(&ticket).unwrap();
    assert_eq!(sighting.lines().next(), Some(new.as_str()));
    let body = ticket.body;
    assert!(body.contains(&format!("ticket {new} landed")), "{body}");
    assert!(!body.contains(&old), "{body}");
}

#[test]
fn candidate_mode_suppresses_master_lag_and_regression_stalls_past_four_hours() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let mut policy = ignite_core::tipround::shared::Policy::default();
    policy.candidate.enabled = true;
    policy.candidate.revert_first = true;
    hub::candidate_round::publish(&conn, &policy).unwrap();

    landing(&mut conn, &clock);
    // An unclaimed open regression whose stall would otherwise trigger a regression-stall ticket
    // and, past four hours, a master-lag ticket.
    let regression = file_regression(&mut conn, &clock, "rust:alpha", "aaaa111");
    record_failed_tip(&mut conn, &clock, "aaaa111", "rust:alpha");
    clock.advance(5.0 * 3600.0);

    let filed = justiciar::master_lag(&mut conn, clock.now()).unwrap();
    assert!(filed.is_empty(), "expected no filings, got {filed:?}");
    assert_eq!(master_lag_ticket_id(&conn), None);

    let report = super::Upkeep::new(None)
        .unwrap()
        .pass(&mut conn, clock.now())
        .unwrap();
    assert!(
        report.tickets_filed.is_empty(),
        "Upkeep::pass must not file master-lag or regression-stall tickets in candidate mode: {:?}",
        report.tickets_filed
    );
    assert_eq!(master_lag_ticket_id(&conn), None);
    let open_regression = tickets::load(&conn, &regression).unwrap().unwrap();
    assert!(
        !open_regression.metadata.contains_key(justiciar::TOLD_KEY),
        "master_lag must not poll or tell regressions while candidate mode is active"
    );
    assert_eq!(
        super::tests::all_tickets(&conn, clock.now()).len(),
        2,
        "only the landing and regression tickets should exist"
    );
}

fn train_hub(clock: &FakeClock) -> rusqlite::Connection {
    use ignite_core::config::Candidate;
    use ignite_core::tipround::shared::{
        Policy,
        train::{Settings, VERSION},
    };

    let conn = hub::open_in_memory().unwrap();
    conn.execute(
        "INSERT INTO machines(id,name,os,cores,memory_mb,version,last_seen,train_version) VALUES
        ('m-1','verifier','linux',8,8192,'test',?1,?2)",
        params![clock.now().to_string(), VERSION],
    )
    .unwrap();
    let policy = Policy {
        candidate: Candidate {
            enabled: true,
            canonical_hosts: [(Os::Linux, "verifier".into())].into(),
            ..Candidate::default()
        },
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
        train_version: Some(VERSION),
        ..Policy::default()
    };
    hub::candidate_round::publish(&conn, &policy).unwrap();
    conn
}

#[test]
fn train_collection_has_no_legacy_alert_and_escalates_at_six_hours_of_active_age() {
    use ignite_core::config::Rules;
    use ignite_core::tipround::shared::train::LandingGroup;
    use ignite_store::hub::{candidate_round, emergency, train};

    let clock = start();
    let mut conn = train_hub(&clock);
    // A receipt just after 6 AM Pacific can wait almost six hours for noon.
    clock.advance(2.0 * 3600.0 + 1.0);
    let ticket = landing(&mut conn, &clock);
    let receipt: Commit = "bbbb".parse().unwrap();
    let accepted_at = clock.now();
    candidate_round::accept(&conn, &receipt, accepted_at, false).unwrap();
    let rules = Rules {
        freeze_after_hours: 12.0,
        ..Rules::default()
    };
    let upkeep = super::Upkeep::new(None).unwrap();
    clock.advance(4.0 * 3600.0);
    assert!(
        justiciar::master_lag(&mut conn, clock.now())
            .unwrap()
            .is_empty()
    );
    assert!(
        upkeep
            .incident_pass(&mut conn, clock.now())
            .unwrap()
            .is_empty()
    );

    assert!(!justiciar::master_lagging(&conn, clock.now()).unwrap());
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();
    train::start(
        &tx,
        &"aaaa".parse().unwrap(),
        clock.now(),
        &receipt,
        &[LandingGroup {
            receipt: receipt.clone(),
            accepted_at,
            commits: vec![receipt.clone()],
            tickets: vec![(ticket.parse().unwrap(), None)],
            dependents: Vec::new(),
        }],
        clock.now(),
    )
    .unwrap();
    tx.commit().unwrap();
    clock.advance(6.0 * 3600.0 - 1.0);
    assert!(
        upkeep
            .incident_pass(&mut conn, clock.now())
            .unwrap()
            .is_empty()
    );
    clock.advance(1.0);
    assert!(justiciar::master_lagging(&conn, clock.now()).unwrap());
    assert!(
        justiciar::master_lag(&mut conn, clock.now())
            .unwrap()
            .is_empty()
    );
    let filed = upkeep.incident_pass(&mut conn, clock.now()).unwrap();
    assert_eq!(filed.len(), 1);
    let escalation = tickets::load(&conn, &filed[0].ticket).unwrap().unwrap();
    assert_eq!(
        escalation.title,
        "Release train 1 has been active for six hours"
    );
    assert!(justiciar::holds_open(&conn, &filed[0].ticket).unwrap());
    assert!(!justiciar::parked_master_lag(&conn, &escalation, clock.now()).unwrap());
    assert_eq!(master_lag_ticket_id(&conn), None);
    assert_eq!(escalation.priority, 0);
    assert_eq!(
        upkeep.incident_pass(&mut conn, clock.now()).unwrap()[0].change,
        Change::Unchanged
    );
    assert!(
        !super::freeze::pass(&mut conn, &rules, clock.now())
            .unwrap()
            .frozen
    );
    assert!(emergency::in_force(&conn, clock.now()).unwrap().is_none());
}

fn train_with_adaptation(clock: &FakeClock) -> (rusqlite::Connection, String) {
    use ignite_core::tipround::shared::train::{
        BranchDisposition, Disposition, LandingGroup, Phase,
    };
    use ignite_store::hub::{candidate_round, train};

    let mut conn = train_hub(clock);
    clock.advance(2.0 * 3600.0 + 1.0);
    let ticket = landing(&mut conn, clock);
    let receipt: Commit = "bbbb".parse().unwrap();
    let accepted_at = clock.now();
    candidate_round::accept(&conn, &receipt, accepted_at, false).unwrap();

    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();
    let mut record = train::start(
        &tx,
        &"aaaa".parse().unwrap(),
        clock.now(),
        &receipt,
        &[LandingGroup {
            receipt: receipt.clone(),
            accepted_at,
            commits: vec![receipt.clone()],
            tickets: vec![(ticket.parse().unwrap(), None)],
            dependents: Vec::new(),
        }],
        clock.now(),
    )
    .unwrap();
    tx.commit().unwrap();

    let adaptation = apply(
        &mut conn,
        vec![create(
            "Adapt release train 1 repair to staging",
            TicketType::Bug,
            None,
            &[],
        )],
        clock.now(),
    )[0]
    .clone();

    let repair: Commit = "cccc".parse().unwrap();
    record.phase = Phase::Verifying;
    record.pin.generation = 2;
    record.pin.head = repair.clone();
    conn.execute(
        "UPDATE train_records SET record_json=?1",
        [serde_json::to_string(&record).unwrap()],
    )
    .unwrap();
    let disposition = Disposition {
        pin: record.pin,
        source: repair.clone(),
        owner: ticket.parse().unwrap(),
        train: BranchDisposition::Applied(repair.clone()),
        staging: BranchDisposition::Adaptation(adaptation.parse().unwrap()),
        evidence: Vec::new(),
        verified_replacement: None,
    };
    conn.execute(
        "INSERT INTO train_dispositions(train, source, excluded, disposition_json)
         VALUES (?1, ?2, 0, ?3)",
        params![
            i64::try_from(disposition.pin.train.0).unwrap(),
            repair.as_str(),
            serde_json::to_string(&disposition).unwrap(),
        ],
    )
    .unwrap();

    clock.advance(6.0 * 3600.0);
    // The verifier still reports in. An offline verifier would get its own repair ticket.
    conn.execute(
        "UPDATE machines SET last_seen=?1",
        [clock.now().to_string()],
    )
    .unwrap();
    (conn, adaptation)
}

fn promote(conn: &mut rusqlite::Connection, clock: &FakeClock) {
    use ignite_core::tipround::shared::train::{Mutation, Operation, Phase};
    use ignite_store::hub::train;

    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();
    let record = train::status(&tx).unwrap().active.unwrap();
    let now = clock.now();
    let writer = "m-1".parse().unwrap();
    let claim = |operation| {
        train::claim(
            &tx,
            &record.pin,
            &operation,
            &writer,
            now,
            now.plus_seconds(60.0),
        )
        .unwrap()
    };
    train::set_phase(
        &tx,
        &claim(Operation::Verify(Os::Linux)),
        Phase::Promoting,
        now,
    )
    .unwrap();
    let effect = Mutation {
        lease: claim(Operation::Promote),
        operation: Operation::Promote,
        expected_ref: Some(record.expected_master),
        target: record.pin.head,
    };
    assert_eq!(
        train::intent(&tx, &effect, now).unwrap(),
        train::Intent::New
    );
    assert_eq!(
        train::observe(&tx, &effect.lease, &effect.id(), Some(&effect.target), now).unwrap(),
        train::Completion::Finalized
    );
    tx.commit().unwrap();
}

#[test]
fn an_open_staging_adaptation_cannot_hide_stalled_verification_or_a_late_join() {
    use ignite_core::tipround::shared::train::ADAPTATION_WAIT_SECONDS;

    let clock = start();
    let (mut conn, _) = train_with_adaptation(&clock);
    let upkeep = super::Upkeep::new(None).unwrap();
    let filed = upkeep.incident_pass(&mut conn, clock.now()).unwrap();
    assert_eq!(filed.len(), 1);
    let escalation = tickets::load(&conn, &filed[0].ticket).unwrap().unwrap();
    assert_eq!(
        escalation.title,
        "Release train 1 has been active for six hours"
    );
    let parked = |conn: &rusqlite::Connection| {
        justiciar::parked_master_lag(conn, &escalation, clock.now()).unwrap()
    };
    assert!(!parked(&conn));

    promote(&mut conn, &clock);
    clock.advance(ADAPTATION_WAIT_SECONDS - 1.0);
    assert!(parked(&conn));
    clock.advance(1.0);
    assert!(!parked(&conn));
}

#[test]
fn an_open_adaptation_holds_the_alert_during_reconciliation_until_closed() {
    let clock = start();
    let (mut conn, adaptation) = train_with_adaptation(&clock);
    promote(&mut conn, &clock);
    let upkeep = super::Upkeep::new(None).unwrap();
    assert!(
        upkeep
            .incident_pass(&mut conn, clock.now())
            .unwrap()
            .is_empty()
    );

    conn.execute(
        "UPDATE tickets SET status = 'closed' WHERE id = ?1",
        params![adaptation],
    )
    .unwrap();

    let filed = upkeep.incident_pass(&mut conn, clock.now()).unwrap();
    assert_eq!(filed.len(), 1);
    let escalation = tickets::load(&conn, &filed[0].ticket).unwrap().unwrap();
    assert_eq!(
        escalation.title,
        "Release train 1 has been active for six hours"
    );
}
