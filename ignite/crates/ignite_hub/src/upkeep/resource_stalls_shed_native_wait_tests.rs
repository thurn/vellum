//! A native repair whose fix has landed but not reached `master` waits for the sweep, open
//! and attached, after its worker runs `ignite release --hold-until sweep:<commit>`.

use super::*;
use crate::routes::dispatch::tests::{claim, post as dispatch};
use crate::upkeep::freeze_holds::{HOLD_SWEEP, SWEEP_HOLD_LASTS_S};
use ignite_core::time::Timestamp;
use ignite_store::hub::tip_coverage::native::active;

/// A failure at `aaaa` owned by a dedicated ticket, and a ticket that landed `bbbb` without
/// recording a pass of the check, as a fix waiting in a release train has not yet.
fn failing() -> (Connection, String) {
    let mut conn = setup();
    let fail = report(&mut conn, "aaaa", 1, Some(false));
    assert_eq!(post(&mut conn, &fail, 1), 200);
    let owner = repairs(&conn).unwrap()[0]
        .owner
        .clone()
        .unwrap()
        .to_string();
    let fix = create_ticket(
        &mut conn,
        TicketFields {
            title: Some("Fix the budget".into()),
            ..TicketFields::default()
        },
        None,
    );
    let work = serde_json::json!({"commits":["bbbb1234"],"files":[],"note":"repaired"});
    conn.execute(
        "UPDATE tickets SET status='closed',landed=?2,landed_at=?3,closed_at=?3 WHERE id=?1",
        params![fix.as_str(), work.to_string(), at(2).to_string()],
    )
    .unwrap();
    (conn, owner)
}

/// Has a worker claim `id` and release it waiting for a sweep of `fix`.
fn wait_for(conn: &mut Connection, id: &str, fix: &str, minute: u32) -> (u16, serde_json::Value) {
    let (status, reply) = dispatch(conn, "/claims", &claim(id, "local_a"), at(minute));
    assert_eq!(status, 200, "{reply}");
    let body = serde_json::json!({"ticket": id, "machine": "m-1", "session": "local_a",
        "reason": "the fix waits in the release train", "hold": {"sweep": fix}});
    dispatch(conn, "/release", &body, at(minute))
}

fn upkeep(conn: &mut Connection, minute: u32) {
    record(conn, "m-1", minute..=minute, healthy());
    Upkeep::new(None).unwrap().pass(conn, at(minute)).unwrap();
}

fn ready(conn: &Connection, id: &str, minute: u32) -> bool {
    tickets::ready(conn, at(minute))
        .unwrap()
        .iter()
        .any(|ready| ready.as_str() == id)
}

fn comments(conn: &Connection, id: &str) -> String {
    tickets::comments(conn, id)
        .unwrap()
        .into_iter()
        .map(|c| c.text)
        .collect::<Vec<_>>()
        .join("\n")
}

/// Promotes `bbbb1234` into the `master` `cccc` at `minute`.
fn promote(conn: &Connection, minute: u32) {
    conn.execute(
        "INSERT INTO promoted_commits VALUES('bbbb1234','cccc',?1,NULL),('cccc','cccc',?1,NULL)",
        [at(minute).to_string()],
    )
    .unwrap();
}

/// Moves the sweep's next run to `minute`, as a pass of an earlier `master` would.
fn due_at(conn: &Connection, minute: u32) {
    let mut row = active(conn).unwrap().remove(0);
    row.due = at(minute);
    row.next_try = at(minute);
    conn.execute(
        "UPDATE native_coverage SET snapshot=?1",
        [serde_json::to_string(&row).unwrap()],
    )
    .unwrap();
}

fn due(conn: &Connection) -> Timestamp {
    active(conn).unwrap()[0].due
}

#[test]
fn a_fix_in_a_pending_train_keeps_its_owner_until_the_sweep_passes() {
    let (mut conn, id) = failing();
    let (status, reply) = wait_for(&mut conn, &id, "bbbb", 3);
    assert_eq!(status, 200, "{reply}");
    let held = ticket(&conn, &id);
    assert_eq!(held.status, Status::Open);
    assert_eq!(held.metadata[HOLD_SWEEP]["fix"], "bbbb1234");
    assert!(comments(&conn, &id).contains("Held until a native sweep"));
    // Repeated upkeep, and a retry still failing at the held-back `master`, send nobody.
    for minute in [10, 20] {
        let retry = report(&mut conn, "aaaa", minute, Some(false));
        assert_eq!(post(&mut conn, &retry, minute), 200);
        upkeep(&mut conn, minute + 1);
        assert_eq!(ticket(&conn, &id).status, Status::Open);
        assert!(!ready(&conn, &id, minute + 1));
        assert_eq!(all_tickets(&conn, at(minute + 1)).len(), 2);
        assert_eq!(
            repairs(&conn).unwrap()[0].owner.as_ref().unwrap().as_str(),
            id
        );
    }
    assert_eq!(gate(&mut conn, &id), ["frames:table"]);
    // Promotion makes the sweep due at once instead of at its next scheduled run.
    due_at(&conn, 600);
    promote(&conn, 30);
    upkeep(&mut conn, 31);
    assert!(due(&conn) <= at(31));
    assert_eq!(ticket(&conn, &id).metadata[HOLD_SWEEP]["hastened"], true);
    assert!(!ready(&conn, &id, 31));
    // Only the accepted pass resolves the owner.
    let pass = report(&mut conn, "cccc", 36, Some(true));
    assert_eq!(post(&mut conn, &pass, 36), 200);
    assert!(repairs(&conn).unwrap().is_empty());
    assert_eq!(ticket(&conn, &id).status, Status::Closed);
}

#[test]
fn a_failure_with_the_fix_or_an_expired_wait_restores_dispatch() {
    let (mut conn, id) = failing();
    assert_eq!(wait_for(&mut conn, &id, "bbbb1234", 3).0, 200);
    promote(&conn, 5);
    let fail = report(&mut conn, "cccc", 6, Some(false));
    assert_eq!(post(&mut conn, &fail, 6), 200);
    upkeep(&mut conn, 7);
    let woken = ticket(&conn, &id);
    assert_eq!(woken.status, Status::Open);
    assert!(!woken.metadata.contains_key(HOLD_SWEEP));
    assert!(woken.defer_until.is_none());
    assert!(comments(&conn, &id).contains("which contains bbbb1234"));
    assert!(ready(&conn, &id, 7));

    let (mut conn, id) = failing();
    assert_eq!(wait_for(&mut conn, &id, "bbbb", 3).0, 200);
    upkeep(&mut conn, 4);
    assert!(!ready(&conn, &id, 4));
    let lapsed = 3 + (SWEEP_HOLD_LASTS_S / 60.0) as u32 + 1;
    upkeep(&mut conn, lapsed);
    assert!(!ticket(&conn, &id).metadata.contains_key(HOLD_SWEEP));
    assert!(comments(&conn, &id).contains("lapsed"));
    assert!(ready(&conn, &id, lapsed));
}

#[test]
fn a_wait_needs_a_landed_unreverted_fix_the_failing_master_lacks() {
    let (mut conn, id) = failing();
    let (status, reply) = wait_for(&mut conn, &id, "dddd", 3);
    assert_eq!(status, 400, "{reply}");
    // The fix already reached the failing `master`.
    conn.execute(
        "INSERT INTO promoted_commits VALUES('bbbb1234','aaaa',?1,NULL)",
        [at(0).to_string()],
    )
    .unwrap();
    let (status, reply) = dispatch(
        &mut conn,
        "/release",
        &serde_json::json!({"ticket": id, "machine": "m-1", "session": "local_a",
            "reason": "waits", "hold": {"sweep": "bbbb"}}),
        at(4),
    );
    assert_eq!(status, 400, "{reply}");
    assert!(reply.to_string().contains("already contains"), "{reply}");
}

/// An ordinary close without a landing still reopens for a failure at another `master`, and
/// a ticket that comes back drops a wait it had before.
#[test]
fn an_unverified_close_still_reopens_without_its_old_wait() {
    let (mut conn, id) = failing();
    assert_eq!(wait_for(&mut conn, &id, "bbbb", 3).0, 200);
    crate::upkeep::tests::apply(
        &mut conn,
        vec![Operation::Close {
            id: id.clone(),
            reason: "already fixed".into(),
            include_ready: false,
        }],
        at(4),
    );
    let newer = report(&mut conn, "eeee", 10, Some(false));
    assert_eq!(post(&mut conn, &newer, 10), 200);
    let reopened = ticket(&conn, &id);
    assert_eq!(reopened.status, Status::Open);
    assert!(!reopened.metadata.contains_key(HOLD_SWEEP));
    assert!(reopened.defer_until.is_none());
    assert!(ready(&conn, &id, 10));
}
