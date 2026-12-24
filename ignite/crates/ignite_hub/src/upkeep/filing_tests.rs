//! A report of a sighting that a ticket with its signature already holds files nothing, even
//! after a worker closed that ticket; new evidence reopens a recently closed ticket.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::time::Duration;

use rusqlite::Connection;

use ignite_core::config::Os;
use ignite_core::ids::MachineId;
use ignite_core::protocol::hub::MachineRegister;
use ignite_core::protocol::tickets::{BatchRequest, Operation, Status, TicketFields, TicketType};
use ignite_core::time::Timestamp;
use ignite_core::traits::Clock;
use ignite_store::hub::batch;
use ignite_store::hub::{self, fleet, tickets};

use super::super::clearing_kinds::BUILD_FAILED_CATEGORY;
use super::super::signature::Signature;
use super::super::tests::{apply, comment_count, create, start, ticket};
use super::{
    Author, BLOCKED_TIPS_KEY, CHECKS_KEY, Change, Filed, Filing, REOPEN_SECONDS, UPKEEP, file,
    file_or,
};
use crate::upkeep::fenced::ATTEMPTS;

fn report(evidence: &str) -> Filing {
    Filing {
        signature: Signature::of_subject("cygnus", "machine-health"),
        evidence: evidence.to_owned(),
        fields: TicketFields {
            title: Some("cygnus is unhealthy".to_owned()),
            body: Some(format!("Seen in {evidence}.")),
            ticket_type: Some(TicketType::Bug),
            ..TicketFields::default()
        },
        deps: Vec::new(),
        released: true,
        person: false,
        any_machine: false,
    }
}

/// A worker, not upkeep, closes the ticket after finding nothing to fix.
fn worker_closes(conn: &mut Connection, id: &str, now: Timestamp) {
    let close = Operation::Close {
        id: id.to_owned(),
        reason: "nothing to fix".to_owned(),
        include_ready: false,
    };
    apply(conn, vec![close], now);
    assert_eq!(ticket(conn, id).status, Status::Closed);
}

fn ticket_count(conn: &Connection) -> i64 {
    conn.query_row("SELECT count(*) FROM tickets", [], |row| row.get(0))
        .unwrap()
}

#[test]
fn a_sighting_a_worker_closed_is_not_filed_again() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let first = file(&mut conn, UPKEEP, &report("boot-1"), clock.now()).unwrap();
    assert_eq!(first.change, Change::Created);
    clock.advance(600.0);
    worker_closes(&mut conn, &first.ticket, clock.now());

    clock.advance(600.0);
    let again = file(&mut conn, UPKEEP, &report("boot-1"), clock.now()).unwrap();
    assert_eq!(
        again,
        Filed {
            ticket: first.ticket.clone(),
            change: Change::Unchanged,
        }
    );
    assert_eq!(ticket_count(&conn), 1);
    assert_eq!(ticket(&conn, &first.ticket).status, Status::Closed);
}

#[test]
fn new_evidence_within_the_window_reopens_a_ticket_a_worker_closed() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let first = file(&mut conn, UPKEEP, &report("boot-1"), clock.now()).unwrap();
    worker_closes(&mut conn, &first.ticket, clock.now());
    let comments = comment_count(&conn, &first.ticket);

    clock.advance(REOPEN_SECONDS - 3_600.0);
    let mut returning = report("boot-2");
    returning.fields.title = Some("cygnus is unhealthy again".to_owned());
    let back = file(&mut conn, UPKEEP, &returning, clock.now()).unwrap();
    assert_eq!(
        back,
        Filed {
            ticket: first.ticket.clone(),
            change: Change::Reopened,
        }
    );
    assert_eq!(ticket_count(&conn), 1);
    let reopened = ticket(&conn, &first.ticket);
    assert_eq!(reopened.status, Status::Open);
    assert_eq!(reopened.title, "cygnus is unhealthy again");
    assert_eq!(reopened.body, "Seen in boot-2.");
    let texts = tickets::comments(&conn, &first.ticket).unwrap();
    assert_eq!(texts.len(), comments + 1);
    assert!(texts.last().unwrap().text.contains("Seen in boot-2."));
}

#[test]
fn new_evidence_after_the_window_files_a_ticket_naming_the_old_one() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let first = file(&mut conn, UPKEEP, &report("boot-1"), clock.now()).unwrap();
    worker_closes(&mut conn, &first.ticket, clock.now());

    clock.advance(REOPEN_SECONDS + 3_600.0);
    let later = file(&mut conn, UPKEEP, &report("boot-2"), clock.now()).unwrap();
    assert_eq!(later.change, Change::Created);
    assert_ne!(later.ticket, first.ticket);
    assert_eq!(ticket(&conn, &first.ticket).status, Status::Closed);
    let body = ticket(&conn, &later.ticket).body;
    assert!(body.contains(&first.ticket), "{body}");
}

#[test]
fn the_signature_lookup_uses_an_index() {
    let conn = hub::open_in_memory().unwrap();
    let plan: Vec<String> = conn
        .prepare(
            "EXPLAIN QUERY PLAN SELECT id FROM tickets
             WHERE json_extract(metadata, '$.ignite_signature') = ?1",
        )
        .unwrap()
        .query_map(["key"], |row| row.get::<_, String>(3))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert!(
        plan.iter().any(|step| step.contains("tickets_signature")),
        "{plan:?}"
    );
}

fn register_host(conn: &Connection, id: &str, name: &str, os: Os, now: Timestamp) -> MachineId {
    let machine = MachineId::new(id).unwrap();
    fleet::register(
        conn,
        &MachineRegister {
            machine: machine.clone(),
            name: name.to_owned(),
            os,
            cores: 16,
            memory_mb: 32768,
            families: Vec::new(),
            version: "abc1234".to_owned(),
        },
        now,
    )
    .unwrap();
    machine
}

#[test]
fn reopening_refreshes_obsolete_automatic_pins_and_keeps_unrelated_labels() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let multivac = register_host(&conn, "m-11111111", "multivac", Os::Macos, clock.now());
    let cygnus = register_host(&conn, "m-22222222", "cygnus", Os::Linux, clock.now());
    let multivac_author = Author {
        actor: "ignite-daemon",
        machine: multivac.as_str(),
    };
    let cygnus_author = Author {
        actor: "ignite-daemon",
        machine: cygnus.as_str(),
    };

    let mut legacy = Filing {
        signature: Signature::of_subject("rust-tests", BUILD_FAILED_CATEGORY),
        evidence: "commit-1@m-11111111".to_owned(),
        fields: TicketFields {
            title: Some("Build fails: rust-tests".to_owned()),
            body: Some("Legacy build failure on multivac.".to_owned()),
            ticket_type: Some(TicketType::Bug),
            labels: Some(vec![
                "incomplete".to_owned(),
                "check:rust".to_owned(),
                "machine:multivac".to_owned(),
            ]),
            needs_os: Some(Some(Os::Macos)),
            ..TicketFields::default()
        },
        deps: Vec::new(),
        released: true,
        person: false,
        any_machine: false,
    };
    let first = file(&mut conn, multivac_author, &legacy, clock.now()).unwrap();
    assert_eq!(first.change, Change::Created);

    // An unrelated manual label change does not lock automatic machine or OS restrictions.
    apply(
        &mut conn,
        vec![Operation::Update {
            id: first.ticket.clone(),
            set: None,
            add_labels: vec!["triage-note".to_owned()],
            remove_labels: Vec::new(),
            set_meta: BTreeMap::new(),
            unset_meta: Vec::new(),
        }],
        clock.now(),
    );
    worker_closes(&mut conn, &first.ticket, clock.now());

    clock.advance(3_600.0);
    legacy.evidence = "commit-2@m-22222222".to_owned();
    legacy.fields.body = Some("Build failure returned on cygnus.".to_owned());
    legacy.fields.labels = Some(vec!["incomplete".to_owned(), "check:rust".to_owned()]);
    legacy.fields.needs_os = Some(None);
    legacy.any_machine = true;
    let back = file(&mut conn, cygnus_author, &legacy, clock.now()).unwrap();
    assert_eq!(
        back,
        Filed {
            ticket: first.ticket.clone(),
            change: Change::Reopened,
        }
    );

    let reopened = ticket(&conn, &first.ticket);
    assert!(
        reopened.labels.iter().all(|l| !l.starts_with("machine:")),
        "{:?}",
        reopened.labels
    );
    assert_eq!(reopened.needs_os, None);
    for expected in ["incomplete", "check:rust", "hub", "triage-note"] {
        assert!(
            reopened.labels.contains(&expected.to_owned()),
            "missing {expected} in {:?}",
            reopened.labels
        );
    }
}

#[test]
fn reopening_preserves_manual_routing_decisions_and_host_specific_pins() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let multivac = register_host(&conn, "m-11111111", "multivac", Os::Macos, clock.now());
    let cygnus = register_host(&conn, "m-22222222", "cygnus", Os::Linux, clock.now());
    let multivac_author = Author {
        actor: "ignite-daemon",
        machine: multivac.as_str(),
    };
    let cygnus_author = Author {
        actor: "ignite-daemon",
        machine: cygnus.as_str(),
    };

    // Manual machine and OS routing decisions survive when a portable fault reopens.
    let mut portable = Filing {
        signature: Signature::of_subject("rust-tests", BUILD_FAILED_CATEGORY),
        evidence: "commit-1@m-11111111".to_owned(),
        fields: TicketFields {
            title: Some("Build fails: rust-tests".to_owned()),
            body: Some("Initial build failure.".to_owned()),
            ticket_type: Some(TicketType::Bug),
            labels: Some(vec!["incomplete".to_owned()]),
            needs_os: Some(None),
            ..TicketFields::default()
        },
        deps: Vec::new(),
        released: true,
        person: false,
        any_machine: true,
    };
    let first = file(&mut conn, multivac_author, &portable, clock.now()).unwrap();
    apply(
        &mut conn,
        vec![Operation::Update {
            id: first.ticket.clone(),
            set: Some(TicketFields {
                needs_os: Some(Some(Os::Linux)),
                ..TicketFields::default()
            }),
            add_labels: vec!["machine:multivac".to_owned()],
            remove_labels: Vec::new(),
            set_meta: BTreeMap::new(),
            unset_meta: Vec::new(),
        }],
        clock.now(),
    );
    worker_closes(&mut conn, &first.ticket, clock.now());

    clock.advance(3_600.0);
    portable.evidence = "commit-2@m-22222222".to_owned();
    let back = file(&mut conn, cygnus_author, &portable, clock.now()).unwrap();
    assert_eq!(back.change, Change::Reopened);
    let reopened = ticket(&conn, &first.ticket);
    assert!(
        reopened.labels.contains(&"machine:multivac".to_owned()),
        "{:?}",
        reopened.labels
    );
    assert_eq!(reopened.needs_os, Some(Os::Linux));

    // Host-specific control: a non-portable fault keeps its machine and OS pins on reopen.
    let mut host_fault = Filing {
        signature: Signature::of_subject("multivac", "cannot-run"),
        evidence: "commit-1@m-11111111".to_owned(),
        fields: TicketFields {
            title: Some("Checks cannot run on multivac".to_owned()),
            body: Some("no display".to_owned()),
            ticket_type: Some(TicketType::Bug),
            labels: Some(vec!["incomplete".to_owned(), "machine:multivac".to_owned()]),
            needs_os: Some(Some(Os::Macos)),
            ..TicketFields::default()
        },
        deps: Vec::new(),
        released: true,
        person: false,
        any_machine: false,
    };
    let host_first = file(&mut conn, multivac_author, &host_fault, clock.now()).unwrap();
    worker_closes(&mut conn, &host_first.ticket, clock.now());

    clock.advance(3_600.0);
    host_fault.evidence = "commit-2@m-11111111".to_owned();
    let host_back = file(&mut conn, multivac_author, &host_fault, clock.now()).unwrap();
    assert_eq!(host_back.change, Change::Reopened);
    let host_reopened = ticket(&conn, &host_first.ticket);
    assert!(
        host_reopened
            .labels
            .contains(&"machine:multivac".to_owned()),
        "{:?}",
        host_reopened.labels
    );
    assert_eq!(host_reopened.needs_os, Some(Os::Macos));
}

#[test]
fn reopening_replaces_stale_checks_and_blocked_tips_from_previous_occurrence() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let first_filing = Filing {
        signature: Signature::of_subject("engine-bins", BUILD_FAILED_CATEGORY),
        evidence: "commit-1@m-1".to_owned(),
        fields: TicketFields {
            title: Some("Build fails: engine-bins".to_owned()),
            body: Some("First build failure.".to_owned()),
            ticket_type: Some(TicketType::Bug),
            labels: Some(vec!["incomplete".to_owned(), "check:card-text".to_owned()]),
            metadata: Some(BTreeMap::from([(
                CHECKS_KEY.to_owned(),
                serde_json::json!(["card-text:a", "recording-references:corpus"]),
            )])),
            ..TicketFields::default()
        },
        deps: Vec::new(),
        released: false,
        person: false,
        any_machine: true,
    }
    .holding_tip("commit-1");
    let first = file(&mut conn, UPKEEP, &first_filing, clock.now()).unwrap();
    worker_closes(&mut conn, &first.ticket, clock.now());

    // A later occurrence for the same product holds back only `oracle:listing` on `commit-2`.
    // Stale checks and tips from the closed occurrence must not remain on the reopened ticket.
    clock.advance(3_600.0);
    let second_filing = Filing {
        signature: Signature::of_subject("engine-bins", BUILD_FAILED_CATEGORY),
        evidence: "commit-2@m-2".to_owned(),
        fields: TicketFields {
            title: Some("Build fails: engine-bins".to_owned()),
            body: Some("Second build failure.".to_owned()),
            ticket_type: Some(TicketType::Bug),
            labels: Some(vec!["incomplete".to_owned(), "check:oracle".to_owned()]),
            metadata: Some(BTreeMap::from([(
                CHECKS_KEY.to_owned(),
                serde_json::json!(["oracle:listing"]),
            )])),
            ..TicketFields::default()
        },
        deps: Vec::new(),
        released: false,
        person: false,
        any_machine: true,
    }
    .holding_tip("commit-2");
    let back = file(&mut conn, UPKEEP, &second_filing, clock.now()).unwrap();
    assert_eq!(back.change, Change::Reopened);

    let reopened = ticket(&conn, &first.ticket);
    assert_eq!(
        reopened.metadata.get(CHECKS_KEY),
        Some(&serde_json::json!(["oracle:listing"]))
    );
    assert_eq!(
        reopened.metadata.get(BLOCKED_TIPS_KEY),
        Some(&serde_json::json!(["commit-2"]))
    );

    // Once `oracle` lists again, upkeep clears and closes the reopened ticket without waiting
    // on the cached checks from the earlier closed occurrence.
    clock.advance(600.0);
    ignite_store::hub::listings::put(&conn, "oracle", "h1", "[]", "m-2", &clock.now().to_string())
        .unwrap();
    let closed = super::super::clearing::close_cleared(&mut conn, clock.now()).unwrap();
    assert_eq!(closed, vec![first.ticket]);
}

/// Another writer changes an unrelated ticket between every lookup and its write. Every attempt
/// that reads outside the write lock is refused, and the last, which holds it, files the finding.
#[test]
fn a_finding_is_filed_although_another_write_comes_before_every_attempt() {
    let path = ignite_core::test_files::temp_dir().join("filing-under-writes.db");
    let mut conn = hub::open(&path).unwrap();
    let other = RefCell::new(hub::open(&path).unwrap());
    other.borrow().busy_timeout(Duration::ZERO).unwrap();
    let clock = start();
    let unrelated = apply(
        &mut other.borrow_mut(),
        vec![create("Unrelated", TicketType::Task, None, &[])],
        clock.now(),
    );
    let (attempts, writes) = (Cell::new(0), Cell::new(0));

    let filed = file_or(&mut conn, UPKEEP, &report("abc"), clock.now(), |_| {
        attempts.set(attempts.get() + 1);
        let request = BatchRequest {
            preconditions: Vec::new(),
            ops: vec![Operation::Comment {
                id: unrelated[0].clone(),
                text: "Still going.".to_owned(),
            }],
        };
        let mut other = other.borrow_mut();
        // Under the write lock the other connection is refused and writes nothing.
        if batch::apply(&mut other, &request, "test", "m-1", clock.now()).is_ok() {
            writes.set(writes.get() + 1);
        }
        Ok(None)
    })
    .unwrap();

    assert_eq!(filed.change, Change::Created);
    assert_eq!(attempts.get(), ATTEMPTS);
    assert_eq!(writes.get(), ATTEMPTS - 1);
}
