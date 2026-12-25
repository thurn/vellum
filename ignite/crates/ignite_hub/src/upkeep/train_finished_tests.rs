//! Tests for the ticket upkeep files when a release train has passed every check it listed but
//! has not shipped.

use rusqlite::{Connection, TransactionBehavior, params};

use ignite_core::config::{Candidate, Os};
use ignite_core::fakes::FakeClock;
use ignite_core::ids::{Commit, TicketId};
use ignite_core::protocol::tickets::{JUSTICIAR_LABEL, TicketType};
use ignite_core::tipround::shared::Policy;
use ignite_core::tipround::shared::train::{
    BranchDisposition, Disposition, LandingGroup, Settings, VERSION,
};
use ignite_core::traits::Clock;
use ignite_store::hub::{self, candidate_round, tickets, train};

use super::super::clearing_kinds::Verdict;
use super::super::filing::Change;
use super::super::tests::{apply, create, start};
use super::{FINISHED_SECONDS, file, verdict};

fn sha(text: &str) -> Commit {
    text.parse().unwrap()
}

/// A hub with one active train, verified on Linux only, in its verifying phase.
fn verifying_train(clock: &FakeClock) -> Connection {
    let mut conn = hub::open_in_memory().unwrap();
    // The hub publishes a train policy only for a canonical verifier that speaks trains.
    conn.execute(
        "INSERT INTO machines(id, name, os, cores, memory_mb, version, last_seen, train_version)
         VALUES ('m-1', 'verifier', 'linux', 8, 8192, 'x', ?1, ?2)",
        params![clock.now().to_string(), VERSION],
    )
    .unwrap();
    candidate_round::publish(
        &conn,
        &Policy {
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
        },
    )
    .unwrap();
    let ticket = apply(
        &mut conn,
        vec![create("work", TicketType::Task, None, &[])],
        clock.now(),
    )[0]
    .clone();
    let receipt = sha("bbbb");
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();
    train::start(
        &tx,
        &sha("aaaa"),
        clock.now(),
        &receipt,
        &[LandingGroup {
            receipt: receipt.clone(),
            accepted_at: clock.now(),
            commits: vec![receipt.clone()],
            tickets: vec![(ticket.parse().unwrap(), None)],
            dependents: Vec::new(),
        }],
        clock.now(),
    )
    .unwrap();
    tx.commit().unwrap();
    set_phase(&conn, "verifying");
    conn
}

fn set_phase(conn: &Connection, phase: &str) {
    conn.execute(
        "UPDATE train_records SET record_json = json_set(record_json, '$.phase', ?1)",
        [phase],
    )
    .unwrap();
}

/// Stores Linux evidence for the train's current generation.
fn evidence(
    conn: &Connection,
    required: &[&str],
    passed: &[&str],
    failed: &[&str],
    complete: bool,
) {
    let record = train::status(conn).unwrap().active.unwrap();
    let pin = serde_json::to_value(&record.pin).unwrap();
    let json = serde_json::json!({
        "pin": pin,
        "platform": "linux",
        "policy_hash": "0000",
        "listing_complete": complete,
        "required": required,
        "passed": passed,
        "failed": failed,
    });
    conn.execute(
        "INSERT INTO train_evidence(train, generation, platform, evidence_json)
         VALUES (?1, ?2, 'linux', ?3)
         ON CONFLICT(train, generation, platform) DO UPDATE SET evidence_json = excluded.evidence_json",
        params![
            i64::try_from(record.pin.train.0).unwrap(),
            i64::try_from(record.pin.generation).unwrap(),
            json.to_string()
        ],
    )
    .unwrap();
}

/// Release train 2 on 2026-12-16: every listed check passed, but the listing stayed incomplete
/// because the train asked for checks that later commits had renamed. Nothing reported it.
#[test]
fn a_train_that_passed_everything_it_listed_but_does_not_ship_files_one_ticket() {
    let clock = start();
    let mut conn = verifying_train(&clock);
    evidence(&conn, &["a", "b"], &["a", "b"], &[], false);

    assert!(file(&mut conn, clock.now()).unwrap().is_none());
    clock.advance(FINISHED_SECONDS - 1.0);
    assert!(file(&mut conn, clock.now()).unwrap().is_none());
    clock.advance(1.0);
    let filed = file(&mut conn, clock.now()).unwrap().unwrap();
    let ticket = tickets::load(&conn, &filed.ticket).unwrap().unwrap();
    assert_eq!(
        ticket.title,
        "Release train 1 passed every check but has not shipped"
    );
    assert_eq!(ticket.priority, 0);
    assert!(ticket.labels.iter().any(|label| label == JUSTICIAR_LABEL));
    assert!(
        ticket
            .body
            .contains("- linux: 2 checks required, 2 passed, 0 failed, listing incomplete."),
        "{}",
        ticket.body
    );
    assert!(ticket.body.contains("phase is still `verifying`"));
    assert!(
        ticket
            .body
            .contains("so something the hub does not report is holding it."),
        "{}",
        ticket.body
    );

    clock.advance(600.0);
    let again = file(&mut conn, clock.now()).unwrap().unwrap();
    assert_eq!(again.ticket, filed.ticket);
    assert_eq!(again.change, Change::Unchanged);
    assert_eq!(verdict(&conn, &ticket).unwrap(), Verdict::Present);

    // The train moves on: the ticket clears and the wait record goes.
    set_phase(&conn, "complete");
    assert!(file(&mut conn, clock.now()).unwrap().is_none());
    assert!(matches!(
        verdict(&conn, &ticket).unwrap(),
        Verdict::ConfirmedClear(_)
    ));
}

/// Release train 1 on 2026-12-16 sat in `promoting` with complete evidence, because the seal
/// demanded a platform the train does not wait for.
#[test]
fn a_promoting_train_with_complete_evidence_is_reported_too() {
    let clock = start();
    let mut conn = verifying_train(&clock);
    evidence(&conn, &["a"], &["a"], &[], true);
    set_phase(&conn, "promoting");
    assert!(file(&mut conn, clock.now()).unwrap().is_none());
    clock.advance(FINISHED_SECONDS);
    let filed = file(&mut conn, clock.now()).unwrap().unwrap();
    let body = tickets::load(&conn, &filed.ticket).unwrap().unwrap().body;
    assert!(body.contains("listing complete."), "{body}");
    assert!(body.contains("phase is still `promoting`"), "{body}");
}

#[test]
fn a_train_with_work_left_files_nothing() {
    let clock = start();
    let mut conn = verifying_train(&clock);
    // No evidence yet: a verifier that has not posted is another alarm's business.
    assert!(file(&mut conn, clock.now()).unwrap().is_none());
    clock.advance(2.0 * FINISHED_SECONDS);
    assert!(file(&mut conn, clock.now()).unwrap().is_none());

    // A failure belongs to the train's repair, and a check without a verdict is still running.
    evidence(&conn, &["a", "b"], &["a"], &["b"], true);
    assert!(file(&mut conn, clock.now()).unwrap().is_none());
    clock.advance(2.0 * FINISHED_SECONDS);
    assert!(file(&mut conn, clock.now()).unwrap().is_none());
    evidence(&conn, &["a", "b"], &["a"], &[], true);
    clock.advance(2.0 * FINISHED_SECONDS);
    assert!(file(&mut conn, clock.now()).unwrap().is_none());
}

#[test]
fn a_listing_that_grows_restarts_the_wait() {
    let clock = start();
    let mut conn = verifying_train(&clock);
    evidence(&conn, &["a"], &["a"], &[], false);
    assert!(file(&mut conn, clock.now()).unwrap().is_none());
    clock.advance(FINISHED_SECONDS - 60.0);
    // The verifier listed another family and ran it: it is still working.
    evidence(&conn, &["a", "b"], &["a", "b"], &[], false);
    assert!(file(&mut conn, clock.now()).unwrap().is_none());
    clock.advance(FINISHED_SECONDS - 1.0);
    assert!(file(&mut conn, clock.now()).unwrap().is_none());
    clock.advance(1.0);
    assert!(file(&mut conn, clock.now()).unwrap().is_some());
}

/// Release train 35 on 2026-12-24: every check passed, and the train waited for a repair to be
/// copied to `staging`. The ticket said that nothing the hub reported was holding it.
#[test]
fn a_train_waiting_for_a_staging_copy_names_the_repair_and_its_owner() {
    let clock = start();
    let mut conn = verifying_train(&clock);
    evidence(&conn, &["a"], &["a"], &[], true);
    let record = train::status(&conn).unwrap().active.unwrap();
    let repair = sha("cccc");
    let owner: TicketId = apply(
        &mut conn,
        vec![create("repair", TicketType::Task, None, &[])],
        clock.now(),
    )[0]
    .parse()
    .unwrap();
    let copy = Disposition {
        pin: record.pin.clone(),
        source: repair.clone(),
        train: BranchDisposition::Applied(repair.clone()),
        staging: BranchDisposition::Pending,
        owner: owner.clone(),
        evidence: Vec::new(),
        verified_replacement: None,
    };
    conn.execute(
        "INSERT INTO train_dispositions(train, source, excluded, disposition_json)
         VALUES (?1, ?2, 0, ?3)",
        params![
            i64::try_from(record.pin.train.0).unwrap(),
            repair.as_str(),
            serde_json::to_string(&copy).unwrap()
        ],
    )
    .unwrap();

    assert!(file(&mut conn, clock.now()).unwrap().is_none());
    clock.advance(FINISHED_SECONDS);
    let filed = file(&mut conn, clock.now()).unwrap().unwrap();
    let body = tickets::load(&conn, &filed.ticket).unwrap().unwrap().body;
    let line = format!("The copy of repair {repair} (owner {owner}) to `staging`");
    assert!(body.contains(&line), "{body}");
    assert!(!body.contains("does not report"), "{body}");
}
