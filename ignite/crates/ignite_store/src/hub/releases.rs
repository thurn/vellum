//! The `ticket_releases` table: the counted releases of each ticket. A ticket that a worker
//! cannot complete is released and returns to the pool, where the next worker can meet the same
//! obstacle. So the hub counts each release by a worker giving up or by Ignite taking the
//! ticket back (`ReleaseCause::counts`), and once [`HOLD_AFTER_SESSIONS`] different sessions
//! have released a ticket it is held back: the dispatch queue no longer offers it, and a
//! justiciar ticket asks for the ticket to be fixed. Changing the ticket's body or acceptance,
//! or a person releasing it again, forgets its releases ([`reset`]), and so does closing the
//! justiciar ticket ([`forget_for_closed`]). Closing a ticket also clears its own releases so
//! that a later reopen starts with none.
//!
//! One release is enough when `ignite close` had refused the worker because the ticket still
//! carries the mark of a revert ([`RESTORATION_REFUSED`]). The worker found nothing left to land,
//! so the next one would find the same. On December 29, 2026 a second cloud worker was sent to
//! such a ticket and only repeated the first one's work.

use std::collections::{BTreeMap, HashSet};

use rusqlite::{Connection, params};
use serde_json::Value;

use ignite_core::ids::TicketId;
use ignite_core::protocol::hub::ReleaseCause;
use ignite_core::time::Timestamp;

use crate::Result;

/// How many different sessions must have released a ticket before it is held back.
pub const HOLD_AFTER_SESSIONS: usize = 2;

/// The subject a held-back ticket's justiciar ticket is filed under, followed by `:` and the
/// held-back ticket's ID. The hub stores it at `ignite_fault.subject` in the justiciar ticket's
/// metadata.
pub const RELEASED_SUBJECT: &str = "released-repeatedly";

/// The recorded cause of a release by a worker whose `ignite close` was refused because of the
/// ticket's revert mark. `upkeep::restorations` in the hub then closes the ticket, when it can
/// prove that the reverted change is back, or files its justiciar ticket.
pub const RESTORATION_REFUSED: &str = "restoration-refused";

/// One counted release.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Counted {
    pub session: String,
    pub cause: String,
    pub note: String,
    pub at: String,
}

/// A ticket's counted releases, oldest first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Releases {
    pub releases: Vec<Counted>,
}

impl Releases {
    /// The sessions that released the ticket, each once, in the order of their first release.
    #[must_use]
    pub fn sessions(&self) -> Vec<&str> {
        let mut seen = HashSet::new();
        self.releases
            .iter()
            .map(|release| release.session.as_str())
            .filter(|session| seen.insert(*session))
            .collect()
    }

    /// Whether a worker released the ticket after its close was refused for a revert mark.
    #[must_use]
    pub fn restoration_refused(&self) -> bool {
        self.releases
            .iter()
            .any(|release| release.cause == RESTORATION_REFUSED)
    }

    /// Whether enough different sessions released the ticket for it to be held back, or one did
    /// after a refused close ([`Releases::restoration_refused`]).
    #[must_use]
    pub fn held_back(&self) -> bool {
        self.restoration_refused() || self.sessions().len() >= HOLD_AFTER_SESSIONS
    }

    /// Why the ticket is held back, as `ignite ticket show` and the dashboard say it, or
    /// `None` while it is not.
    #[must_use]
    pub fn reason(&self) -> Option<String> {
        if self.restoration_refused() {
            return Some(
                "its worker found nothing left to land and `ignite close` refused because of its \
                 revert mark, so the pool is not offered it until upkeep proves the change is \
                 back, its body or acceptance changes, a person releases it again or its \
                 justiciar ticket closes"
                    .to_owned(),
            );
        }
        self.held_back().then(|| {
            format!(
                "released {} times by {} sessions ({}), so the pool is not offered it until its \
                 body or acceptance changes, a person releases it again or its justiciar ticket \
                 closes",
                self.releases.len(),
                self.sessions().len(),
                self.sessions().join(", ")
            )
        })
    }
}

/// Records a counted release of `ticket` by `session` and returns the ticket's releases with it.
pub fn record(
    conn: &Connection,
    ticket: &str,
    session: &str,
    cause: ReleaseCause,
    note: &str,
    now: Timestamp,
) -> Result<Releases> {
    insert(conn, ticket, session, cause.as_str(), note, now)
}

/// As [`record`], for a release that follows a close refused for a revert mark.
pub fn record_restoration_refused(
    conn: &Connection,
    ticket: &str,
    session: &str,
    note: &str,
    now: Timestamp,
) -> Result<Releases> {
    insert(conn, ticket, session, RESTORATION_REFUSED, note, now)
}

fn insert(
    conn: &Connection,
    ticket: &str,
    session: &str,
    cause: &str,
    note: &str,
    now: Timestamp,
) -> Result<Releases> {
    conn.execute(
        "INSERT INTO ticket_releases (ticket, n, session, cause, note, at)
         VALUES (?1, (SELECT coalesce(max(n), 0) + 1 FROM ticket_releases WHERE ticket = ?1),
                 ?2, ?3, ?4, ?5)",
        params![ticket, session, cause, note, now.to_string()],
    )?;
    of(conn, ticket)
}

/// The counted releases of `ticket`, oldest first.
pub fn of(conn: &Connection, ticket: &str) -> Result<Releases> {
    let mut statement = conn.prepare(
        "SELECT session, cause, note, at FROM ticket_releases WHERE ticket = ?1 ORDER BY n",
    )?;
    let releases = statement
        .query_map([ticket], |row| {
            Ok(Counted {
                session: row.get(0)?,
                cause: row.get(1)?,
                note: row.get(2)?,
                at: row.get(3)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(Releases { releases })
}

/// Forgets the releases of `ticket`, so it is offered again. Returns whether it had any.
pub fn reset(conn: &Connection, ticket: &str) -> Result<bool> {
    Ok(conn.execute("DELETE FROM ticket_releases WHERE ticket = ?1", [ticket])? > 0)
}

/// Forgets the releases of the ticket that a justiciar ticket with `metadata` was filed about,
/// when that justiciar ticket closes. Returns whether that ticket had any.
///
/// A justiciar who fixes the obstacle somewhere else, such as by landing a refactor that the
/// held-back ticket's landing needed, changes neither the held-back ticket's body nor its
/// acceptance. Without this, closing the justiciar ticket left the ticket held back with no open
/// ticket asking anyone to release it.
pub fn forget_for_closed(conn: &Connection, metadata: &BTreeMap<String, Value>) -> Result<bool> {
    let subject = metadata
        .get("ignite_fault")
        .and_then(|fault| fault.get("subject"))
        .and_then(Value::as_str)
        .and_then(|subject| subject.strip_prefix(RELEASED_SUBJECT))
        .and_then(|rest| rest.strip_prefix(':'));
    match subject {
        Some(ticket) => reset(conn, ticket),
        None => Ok(false),
    }
}

/// The tickets that are held back.
pub fn held_back(conn: &Connection) -> Result<HashSet<String>> {
    let mut statement = conn.prepare(&format!(
        "SELECT ticket FROM ticket_releases GROUP BY ticket \
         HAVING count(DISTINCT session) >= {HOLD_AFTER_SESSIONS} \
         OR max(cause = '{RESTORATION_REFUSED}')"
    ))?;
    let held = statement
        .query_map([], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(held)
}

/// `tickets` without the ones that are held back.
pub fn offerable(conn: &Connection, mut tickets: Vec<TicketId>) -> Result<Vec<TicketId>> {
    let held = held_back(conn)?;
    tickets.retain(|ticket| !held.contains(ticket.as_str()));
    Ok(tickets)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hub::{batch, open_in_memory, tickets};
    use ignite_core::protocol::tickets::{BatchRequest, Status};
    use serde_json::json;

    fn now() -> Timestamp {
        Timestamp::parse("2026-11-20T06:00:00Z").unwrap()
    }

    fn apply(conn: &mut Connection, op: &Value) -> TicketId {
        let request: BatchRequest = serde_json::from_value(json!({"ops": [op]})).unwrap();
        let batch::BatchOutcome::Applied(reply) =
            batch::apply_automatic(conn, &request, "upkeep", "local", now()).unwrap()
        else {
            panic!("ticket operation conflicted");
        };
        reply.results[0].id.clone()
    }

    #[test]
    fn closing_clears_counted_releases_before_reopening() {
        let mut conn = open_in_memory().unwrap();
        let id = apply(
            &mut conn,
            &json!({"op": "create", "fields": {"title": "Regression", "status": "open"}}),
        );
        let id = id.as_str();
        record(&conn, id, "local_a", ReleaseCause::GaveUp, "first", now()).unwrap();

        apply(
            &mut conn,
            &json!({"op": "close", "id": id, "reason": "Fixed"}),
        );
        assert!(of(&conn, id).unwrap().releases.is_empty());

        apply(&mut conn, &json!({"op": "reopen", "id": id}));
        assert_eq!(
            tickets::load(&conn, id).unwrap().unwrap().status,
            Status::Open
        );
        assert!(of(&conn, id).unwrap().releases.is_empty());
        let release = record(&conn, id, "local_b", ReleaseCause::GaveUp, "second", now()).unwrap();
        assert!(!release.held_back());
    }

    #[test]
    fn reopening_clears_releases_left_by_an_earlier_close() {
        let mut conn = open_in_memory().unwrap();
        let id = apply(
            &mut conn,
            &json!({"op": "create", "fields": {"title": "Regression", "status": "open"}}),
        );
        let id = id.as_str();
        apply(
            &mut conn,
            &json!({"op": "close", "id": id, "reason": "Fixed"}),
        );
        // Before closes cleared releases, a closed ticket could still have this row.
        record(&conn, id, "local_a", ReleaseCause::GaveUp, "first", now()).unwrap();

        apply(&mut conn, &json!({"op": "reopen", "id": id}));
        assert!(of(&conn, id).unwrap().releases.is_empty());
    }

    #[test]
    fn two_sessions_hold_a_ticket_back_and_one_session_twice_does_not() {
        let conn = crate::hub::open_in_memory().unwrap();
        let gave_up = ReleaseCause::GaveUp;
        record(&conn, "TA", "local_a", gave_up, "first", now()).unwrap();
        let again = record(&conn, "TA", "local_a", gave_up, "again", now()).unwrap();
        assert!(!again.held_back());
        assert!(held_back(&conn).unwrap().is_empty());
        let second = record(&conn, "TA", "local_b", ReleaseCause::TakenBack, "x", now()).unwrap();
        assert!(second.held_back());
        assert_eq!(second.sessions(), ["local_a", "local_b"]);
        assert_eq!(held_back(&conn).unwrap(), HashSet::from(["TA".to_owned()]));
        assert!(reset(&conn, "TA").unwrap());
        assert!(held_back(&conn).unwrap().is_empty());
        assert!(!reset(&conn, "TA").unwrap());
    }

    #[test]
    fn one_release_after_a_refused_close_holds_a_ticket_back_until_it_is_reset() {
        let mut conn = open_in_memory().unwrap();
        let id = apply(
            &mut conn,
            &json!({"op": "create", "fields": {"title": "Menus"}}),
        );
        let refused =
            record_restoration_refused(&conn, id.as_str(), "local_a", "Done", now()).unwrap();
        assert!(refused.held_back());
        assert!(refused.reason().unwrap().contains("revert mark"));
        assert!(offerable(&conn, vec![id.clone()]).unwrap().is_empty());
        assert!(reset(&conn, id.as_str()).unwrap());
        assert_eq!(offerable(&conn, vec![id.clone()]).unwrap(), [id]);
    }
}
