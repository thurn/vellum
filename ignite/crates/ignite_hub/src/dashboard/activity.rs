//! When the session working a ticket was last active.
//!
//! A ticket's `updated_at` changes only when the ticket itself does. A worker that claims a
//! ticket and then builds and lands for hours leaves it alone, so a card that showed
//! `updated_at` said nothing had happened for hours while the worker was busy.

use rusqlite::{Connection, params};

use ignite_core::protocol::tickets::Status;

use super::data::{Card, ReadError};

/// Fills in [`Card::active_at`] for the tickets in progress among `cards`: the latest of the
/// holding session's last transcript line, its last command record for the ticket, and the last
/// heartbeat in which its machine reported it running a command. A session that has done
/// nothing since the claim was last active when it claimed the ticket.
pub fn mark_active<'a>(
    conn: &Connection,
    cards: impl IntoIterator<Item = &'a mut Card>,
) -> Result<(), ReadError> {
    // The home page reads every ticket in progress, so each part uses an index: the session's
    // newest transcript line by `seq`, and records by ticket, which have no index by session.
    let mut statement = conn.prepare(
        "SELECT max(at) FROM (
           SELECT claimed_at AS at FROM tickets WHERE id = ?1
           UNION ALL
           SELECT * FROM (SELECT COALESCE(l.at, l.stored_at) FROM tickets t
             JOIN transcript_lines l ON l.session = COALESCE(t.session, t.assignee)
             WHERE t.id = ?1 ORDER BY l.seq DESC LIMIT 1)
           UNION ALL
           SELECT max(r.at) FROM tickets t
             JOIN records r ON r.ticket = t.id AND r.session = COALESCE(t.session, t.assignee)
             WHERE t.id = ?1
           UNION ALL
           SELECT max(w.last_running_at) FROM tickets t
             JOIN workers w ON w.ticket = t.id AND w.session = COALESCE(t.session, t.assignee)
             WHERE t.id = ?1)",
    )?;
    for card in cards {
        if card.status == Status::InProgress {
            card.active_at = statement.query_row(params![card.id], |row| row.get(0))?;
        }
    }
    Ok(())
}
