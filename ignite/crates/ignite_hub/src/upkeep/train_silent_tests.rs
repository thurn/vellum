//! A release train's repair whose machine stops reporting.

use ignite_core::config::Candidate;
use ignite_core::protocol::hub::Heartbeat;
use ignite_core::protocol::returning::{Reconciled, ReleasedOffline, ReturnOutcome};
use ignite_core::tipround::shared::Policy;
use ignite_core::tipround::shared::train::{Settings, VERSION};

use super::tests::*;
use super::*;
use crate::routes::dispatch::tests::{claim, post};
use crate::upkeep::Upkeep;
use crate::upkeep::returning::reconcile;
use crate::upkeep::tests::{apply, create, start, ticket};
use ignite_core::config::Os;
use ignite_core::traits::Clock;
use ignite_store::hub::open_in_memory;

const MINUTE: f64 = 60.0;
const SESSION: &str = "cli-claude-0a1b2c3d";

/// Claims `id` for `session` on `machine`.
fn hold(conn: &mut Connection, id: &str, session: &str, machine: &str, now: Timestamp) {
    let mut body = claim(id, session);
    body["machine"] = json!(machine);
    let (status, brief) = post(conn, "/claims", &body, now);
    assert_eq!(status, 200, "{brief}");
}

/// A hub that gives a train's repair back after 15 minutes of silence, with the ID of the active
/// train's repair ticket. `SESSION` on m-2 claims it at `now`. The other machine is m-1, which
/// verifies the train.
fn held_repair(now: Timestamp) -> (Connection, String) {
    let conn = open_in_memory().unwrap();
    register(&conn, "m-1", now);
    register(&conn, "m-2", now);
    conn.execute("UPDATE machines SET train_version = ?1", [VERSION])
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
                defer_after_minutes: 600,
                switch_off_unattributed: false,
                repair_after_verdicts: false,
                repair_silent_minutes: 15,
                deadline_minutes: 0,
                helpers: Vec::new(),
            }),
            ..Policy::default()
        },
    )
    .unwrap();
    let (mut conn, train, original) = setup_on(conn, now);
    let (lease, keys) = verdicts(&mut conn, &train.pin, &["unit:one"], false, now);
    let repair = attribute(&mut conn, &lease, &keys[0], &original, now);
    hold(&mut conn, &repair, SESSION, "m-2", now);
    (conn, repair)
}

/// One upkeep pass at `now`, with m-1 reporting.
fn pass(conn: &mut Connection, now: Timestamp) {
    register(conn, "m-1", now);
    Upkeep::new(None).unwrap().pass(conn, now).unwrap();
}

/// What the hub answers when m-2 reports at `now` with `SESSION` still in its tree for `id`.
fn report_again(conn: &mut Connection, id: &str, now: Timestamp) -> Vec<Reconciled> {
    register(conn, "m-2", now);
    let beat: Heartbeat = serde_json::from_value(json!({
        "machine": "m-2",
        "version": "test",
        "workers": [{"session": SESSION, "app": "claude", "role": "worker",
                     "state": "working", "ticket": id, "files": []}],
    }))
    .unwrap();
    reconcile(conn, &beat, now).unwrap()
}

fn answer(id: &str, outcome: ReturnOutcome) -> Vec<Reconciled> {
    vec![Reconciled {
        session: SESSION.parse().unwrap(),
        ticket: id.parse().unwrap(),
        outcome,
    }]
}

#[test]
fn a_silent_machine_loses_a_train_repair_after_15_minutes_and_other_tickets_after_two_hours() {
    let first = start().now();
    let (mut conn, repair) = held_repair(first);
    let ordinary = apply(
        &mut conn,
        vec![create("Ordinary work", TicketType::Task, None, &[])],
        first,
    )
    .remove(0);
    hold(&mut conn, &ordinary, "cli-claude-ffffffff", "m-2", first);
    conn.execute(
        "UPDATE tickets SET metadata = json_set(metadata, '$.saved_branch', ?1) WHERE id = ?2",
        ["refs/ignite/tickets/repair", &repair],
    )
    .unwrap();

    pass(&mut conn, first.plus_seconds(15.0 * MINUTE - 1.0));
    assert_eq!(ticket(&conn, &repair).status, Status::InProgress);

    pass(&mut conn, first.plus_seconds(15.0 * MINUTE));
    let released = ticket(&conn, &repair);
    assert_eq!(released.status, Status::Open);
    assert_eq!((released.machine, released.session), (None, None));
    let comments = tickets::comments(&conn, &repair).unwrap();
    let text = &comments.last().unwrap().text;
    for part in [
        "machine m-2 (m-2) has not reported since 2026-11-17T12:00:00",
        "`refs/ignite/tickets/repair`",
        "tree-01",
    ] {
        assert!(text.contains(part), "{part:?} is not in {text}");
    }

    pass(&mut conn, first.plus_seconds(120.0 * MINUTE - 1.0));
    assert_eq!(ticket(&conn, &ordinary).status, Status::InProgress);
    pass(&mut conn, first.plus_seconds(120.0 * MINUTE));
    assert_eq!(ticket(&conn, &ordinary).status, Status::Open);
}

#[test]
fn a_repair_that_only_the_silent_machine_can_take_is_not_released_early() {
    let first = start().now();
    // Nothing else reports: m-1 went silent at the same time.
    let (mut conn, repair) = held_repair(first);
    Upkeep::new(None)
        .unwrap()
        .pass(&mut conn, first.plus_seconds(20.0 * MINUTE))
        .unwrap();
    assert_eq!(ticket(&conn, &repair).status, Status::InProgress);

    // Another machine reports, but the ticket is pinned to the silent one.
    apply(
        &mut conn,
        vec![Operation::Update {
            id: repair.clone(),
            set: None,
            add_labels: vec!["machine:m-2".into()],
            remove_labels: Vec::new(),
            set_meta: BTreeMap::new(),
            unset_meta: Vec::new(),
        }],
        first,
    );
    for minutes in [20.0, 40.0, 119.0] {
        pass(&mut conn, first.plus_seconds(minutes * MINUTE));
        assert_eq!(ticket(&conn, &repair).status, Status::InProgress);
    }
    pass(&mut conn, first.plus_seconds(120.0 * MINUTE));
    assert_eq!(ticket(&conn, &repair).status, Status::Open);
}

#[test]
fn a_returning_machine_loses_a_repair_another_worker_took_and_gets_back_one_nobody_took() {
    let first = start().now();
    let released_at = first.plus_seconds(15.0 * MINUTE);
    let later = first.plus_seconds(20.0 * MINUTE);

    let (mut conn, repair) = held_repair(first);
    pass(&mut conn, released_at);
    hold(&mut conn, &repair, "cli-codex-99999999", "m-1", released_at);
    assert_eq!(
        report_again(&mut conn, &repair, later),
        answer(&repair, ReturnOutcome::Lost)
    );
    // The hub accepts a train's repair only from the session and machine recorded here, so the
    // returned worker can no longer land its own.
    let taken = ticket(&conn, &repair);
    assert_eq!(taken.status, Status::InProgress);
    assert_eq!(taken.session.unwrap().as_str(), "cli-codex-99999999");
    assert_eq!(taken.machine.unwrap().as_str(), "m-1");

    let (mut conn, repair) = held_repair(first);
    pass(&mut conn, released_at);
    assert!(ReleasedOffline::of(&ticket(&conn, &repair)).is_some());
    assert_eq!(
        report_again(&mut conn, &repair, later),
        answer(&repair, ReturnOutcome::Reclaimed)
    );
    pass(&mut conn, later);
    let kept = ticket(&conn, &repair);
    assert_eq!(kept.status, Status::InProgress);
    assert_eq!(kept.session.unwrap().as_str(), SESSION);
}
