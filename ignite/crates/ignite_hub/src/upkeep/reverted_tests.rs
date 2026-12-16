//! `POST /reverted` against an in-memory hub database.

use rusqlite::Connection;
use serde_json::json;

use ignite_core::ids::{CheckName, Commit, TicketId};
use ignite_core::protocol::hub::Reverted;
use ignite_core::protocol::tickets::{
    EdgeKind, Operation, Status, Ticket, TicketFields, TicketType,
};
use ignite_core::time::Timestamp;
use ignite_core::tipround::CulpritSearch;
use ignite_store::hub::tickets;

use super::filing::Author;
use super::reverted::{self, KEY};
use super::tests::{all_tickets, apply, create, start};

const AUTHOR: Author<'static> = Author {
    actor: "m-1",
    machine: "m-1",
};

fn report(ticket: Option<&str>, revert: &str) -> Reverted {
    Reverted {
        ticket: ticket.map(|t| TicketId::new(t).unwrap()),
        landed: vec![Commit::new("def5678").unwrap()],
        revert: Commit::new(revert).unwrap(),
        checks: vec![CheckName::new("rust:a::b").unwrap()],
        output: "error[E0308]: mismatched types".to_owned(),
        search: CulpritSearch::OneCandidate,
        machine: "m-1".to_owned(),
    }
}

fn setup() -> (Connection, Timestamp, String) {
    let clock = start();
    let now = clock.now();
    let mut conn = ignite_store::hub::open_in_memory().unwrap();
    let ids = apply(
        &mut conn,
        vec![create("Landed", TicketType::Task, None, &[])],
        now,
    );
    let id = ids[0].clone();
    apply(
        &mut conn,
        vec![Operation::Close {
            id: id.clone(),
            reason: "landed".to_owned(),
            include_ready: false,
        }],
        now,
    );
    (conn, now, id)
}

fn load(conn: &Connection, id: &str) -> Ticket {
    tickets::load(conn, id).unwrap().unwrap()
}

use ignite_core::traits::Clock;

#[test]
fn a_reverted_landing_reopens_its_ticket_at_priority_zero() {
    let (mut conn, now, id) = setup();
    let filed = reverted::file(&mut conn, AUTHOR, &report(Some(&id), "abc1234"), now).unwrap();
    assert_eq!(filed, id);
    let ticket = load(&conn, &id);
    assert_eq!(ticket.status, Status::Open);
    assert_eq!(ticket.priority, 0);
    assert_eq!(ticket.metadata[KEY]["revert"], json!("abc1234"));
    assert_eq!(ticket.metadata[KEY]["landed"], json!(["def5678"]));
    assert_eq!(ticket.metadata[KEY]["checks"], json!(["rust:a::b"]));
    let (text,): (String,) = conn
        .query_row("SELECT text FROM comments WHERE ticket = ?1", [&id], |r| {
            Ok((r.get(0)?,))
        })
        .unwrap();
    assert!(text.contains("rust:a::b"), "{text}");
    assert!(text.contains("mismatched types"), "{text}");
    assert!(
        text.contains("apply your work again with: git revert --no-edit abc1234"),
        "{text}"
    );
    assert!(
        text.starts_with(
            "This ticket's work is no longer on the tip: abc1234 reverted it, so your landing \
             must apply it again with `git revert --no-edit abc1234` together with the fix."
        ),
        "{text}"
    );
}

#[test]
fn the_same_revert_reported_twice_changes_nothing() {
    let (mut conn, now, id) = setup();
    reverted::file(&mut conn, AUTHOR, &report(Some(&id), "abc1234"), now).unwrap();
    let before = load(&conn, &id);
    let comments = |conn: &Connection| -> i64 {
        conn.query_row(
            "SELECT COUNT(*) FROM comments WHERE ticket = ?1",
            [&id],
            |r| r.get(0),
        )
        .unwrap()
    };
    let count = comments(&conn);
    reverted::file(
        &mut conn,
        AUTHOR,
        &report(Some(&id), "abc1234"),
        now.plus_seconds(60.0),
    )
    .unwrap();
    assert_eq!(load(&conn, &id), before);
    assert_eq!(comments(&conn), count);
}

#[test]
fn commits_no_landing_recorded_get_a_new_priority_zero_ticket() {
    let (mut conn, now, _) = setup();
    let first = reverted::file(&mut conn, AUTHOR, &report(None, "abc1234"), now).unwrap();
    let again = reverted::file(&mut conn, AUTHOR, &report(None, "abc1234"), now).unwrap();
    assert_eq!(first, again);
    let ticket = load(&conn, &first);
    assert_eq!((ticket.status, ticket.priority), (Status::Open, 0));
    assert!(ticket.body.contains("git revert --no-edit abc1234"));
    assert_eq!(ticket.metadata[KEY]["revert"], json!("abc1234"));
    assert_eq!(all_tickets(&conn, now).len(), 2);
}

#[test]
fn a_session_holding_a_dependent_ticket_is_told_to_release_it() {
    let (mut conn, now, id) = setup();
    let dependent = apply(
        &mut conn,
        vec![Operation::Create {
            fields: TicketFields {
                title: Some("Dependent".to_owned()),
                status: Some(Status::InProgress),
                assignee: Some(Some("local_w1".to_owned())),
                ..TicketFields::default()
            },
            parent: None,
            deps: vec![ignite_core::protocol::tickets::Dependency {
                on: id.clone(),
                kind: Some(EdgeKind::Blocks),
            }],
            request_key: None,
        }],
        now,
    )[0]
    .clone();
    let idle = apply(
        &mut conn,
        vec![create("Idle", TicketType::Task, None, &[&id])],
        now,
    )[0]
    .clone();
    reverted::file(&mut conn, AUTHOR, &report(Some(&id), "abc1234"), now).unwrap();
    let held = load(&conn, &dependent);
    assert_eq!(held.metadata["tell"], json!(1));
    let (text,): (String,) = conn
        .query_row(
            "SELECT text FROM comments WHERE ticket = ?1",
            [&dependent],
            |r| Ok((r.get(0)?,)),
        )
        .unwrap();
    assert!(
        text.contains("Release this ticket with `ignite release`"),
        "{text}"
    );
    assert!(
        text.contains(&format!("handed out again when {id} lands")),
        "{text}"
    );
    // A dependent nobody holds gets nothing: it waits for the reopened ticket by itself.
    assert!(!load(&conn, &idle).metadata.contains_key("tell"));
}

#[test]
fn each_untracked_landing_in_a_range_gets_its_own_repair() {
    let (mut conn, now, _) = setup();
    let mut request = report(None, "abc1234");
    request.search = CulpritSearch::EndedEarly {
        candidates: 2,
        runs: 3,
        why: "the midpoint did not build".into(),
    };
    for commit in ["def5678", "abc5678"] {
        request.landed = vec![Commit::new(commit).unwrap()];
        let id = reverted::file(&mut conn, AUTHOR, &request, now).unwrap();
        let ticket = load(&conn, &id);
        assert_eq!(ticket.metadata[KEY]["range"], json!(true));
        assert!(
            ticket
                .body
                .contains(&format!("git cherry-pick -x {commit}"))
        );
        assert!(!ticket.body.contains("git revert"));
        assert_eq!(
            reverted::file(&mut conn, AUTHOR, &request, now).unwrap(),
            id
        );
    }
    assert_eq!(all_tickets(&conn, now).len(), 3);
}

/// Claims `id` for session `local_a` and lands `commits` under it, as `POST /landed` does;
/// `restores` is what the daemon found about the reverted change.
fn land(
    conn: &mut Connection,
    id: &str,
    commits: &[&str],
    restores: Option<bool>,
    now: Timestamp,
) -> serde_json::Value {
    use ignite_core::protocol::hub::Landed;
    use ignite_core::protocol::tickets::{BatchRequest, LandedWork};
    use ignite_store::hub::batch::{self, BatchOutcome};
    let request = BatchRequest {
        preconditions: Vec::new(),
        ops: vec![Operation::Claim { id: id.to_owned() }],
    };
    assert!(matches!(
        batch::apply(conn, &request, "local_a", "m-1", now).unwrap(),
        BatchOutcome::Applied(_)
    ));
    let landed = Landed {
        ticket: TicketId::new(id).unwrap(),
        machine: "m-1".parse().unwrap(),
        session: "local_a".parse().unwrap(),
        work: LandedWork {
            commits: commits.iter().map(|c| Commit::new(*c).unwrap()).collect(),
            files: vec!["src/a.rs".to_owned()],
            note: "fix: the build".to_owned(),
            ..LandedWork::default()
        },
        fresh: false,
        pressure: None,
        defer_successor: true,
        test_only_files: Vec::new(),
        harness_files: Vec::new(),
        switch_on: Vec::new(),
        retire: Vec::new(),
        still_failing: Vec::new(),
        gate_failures: Vec::new(),
        cloud_gate: None,
        release: None,
        restores_revert: restores,
    };
    let reply = crate::routes::dispatch::landed(conn, &landed, now, &[]).unwrap();
    serde_json::from_slice(&reply.body).unwrap()
}

fn last_comment(conn: &Connection, id: &str) -> String {
    conn.query_row(
        "SELECT text FROM comments WHERE ticket = ?1 ORDER BY n DESC LIMIT 1",
        [id],
        |r| r.get(0),
    )
    .unwrap()
}

/// A tip round once reverted a client feature for a failing Android build. The session that
/// took the reopened ticket landed only the one-line build fix and the ticket closed, so the
/// feature stayed reverted while its ticket said it had landed.
#[test]
fn a_landing_of_only_the_fix_leaves_a_reverted_ticket_open_with_its_mark() {
    let (mut conn, now, id) = setup();
    reverted::file(&mut conn, AUTHOR, &report(Some(&id), "abc1234"), now).unwrap();

    land(
        &mut conn,
        &id,
        &["b0b0b0b"],
        Some(false),
        now.plus_seconds(60.0),
    );

    let ticket = load(&conn, &id);
    assert_eq!(ticket.status, Status::Open);
    assert_eq!(ticket.assignee, None);
    assert_eq!(ticket.metadata[KEY]["revert"], json!("abc1234"));
    let text = last_comment(&conn, &id);
    assert!(
        text.contains("does not apply the ticket's reverted work again"),
        "{text}"
    );
    assert!(text.contains("abc1234 still undoes it"), "{text}");
    assert!(text.contains("git revert --no-edit abc1234"), "{text}");

    // A daemon built before the check says nothing, which does not close it either.
    land(&mut conn, &id, &["c0c0c0c"], None, now.plus_seconds(120.0));
    assert_eq!(load(&conn, &id).status, Status::Open);

    // The revert of the revert together with the fix closes it and clears the mark.
    land(
        &mut conn,
        &id,
        &["d0d0d0d", "e0e0e0e"],
        Some(true),
        now.plus_seconds(180.0),
    );
    let ticket = load(&conn, &id);
    assert_eq!(ticket.status, Status::Closed);
    assert!(!ticket.metadata.contains_key(KEY));
}

#[test]
fn a_ticket_never_reverted_closes_on_any_landing() {
    let (mut conn, now, _) = setup();
    let id = apply(
        &mut conn,
        vec![create("Plain", TicketType::Task, None, &[])],
        now,
    )[0]
    .clone();
    land(&mut conn, &id, &["b0b0b0b"], None, now);
    assert_eq!(load(&conn, &id).status, Status::Closed);
}
