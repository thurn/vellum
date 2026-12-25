//! The landings that rebase conflicts ended, and the landings the hub protects from them (see
//! [`ignite_core::protocol::hub::ProtectionRequest`]).
//!
//! - `landing_conflicts` counts a ticket's landings that a conflict ended. A trigger deletes the
//!   row when the ticket closes, a landing deletes it, and it counts for nothing
//!   [`LOST_KEPT_S`] after the last conflict.
//! - `protected_landings` holds the landings that asked for protection, at most one per ticket.
//!   The [`PROTECTED_AT_ONCE`] that asked first are protected, and the next one's time begins when
//!   one of them ends.
//! - The landings of one ticket are protected for [`PROTECTED_S`] in all. When one ends, the time
//!   it was protected is added to `landing_conflicts.protected_s`, so that a landing which fails
//!   and begins again goes on with the time that is left. The time starts again when the ticket
//!   has lost [`LOST_LANDINGS`] more landings to conflicts.
//! - A protected landing waits only for those that asked before it, so no two wait for each
//!   other.
//! - Some landings never wait for any: repairs of release trains and of regressions, incident
//!   and justiciar tickets, and every landing during an emergency, which refuses the others.

use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};

use ignite_core::protocol::hub::{
    LOST_KEPT_S, LOST_LANDINGS, PROTECTED_AT_ONCE, PROTECTED_S, PROTECTION_TTL_S, ProtectedLanding,
    ProtectionReply, ProtectionRequest, ProtectionStep,
};
use ignite_core::protocol::tickets::{
    INCIDENT_LABEL, JUSTICIAR_LABEL, TRAIN_ADAPTATION_LABEL, TRAIN_REPAIR_LABEL,
};
use ignite_core::time::Timestamp;

use crate::Result;
use crate::hub::results::parse;
use crate::hub::{emergency, tickets};

/// The label of a ticket that repairs a regression.
const REGRESSION_LABEL: &str = "regression";

/// Creates the trigger that forgets a ticket's conflicts whichever route closes it. A trigger is
/// no additive statement for the migration check, but an older hub build that runs with it only
/// deletes rows it never reads.
pub(super) fn create_trigger(tx: &Transaction<'_>) -> Result<()> {
    tx.execute_batch(
        "CREATE TRIGGER landing_conflicts_end_with_ticket AFTER UPDATE OF status ON tickets
         WHEN NEW.status = 'closed'
         BEGIN
           DELETE FROM landing_conflicts WHERE ticket = NEW.id;
           DELETE FROM protected_landings WHERE ticket = NEW.id;
         END;",
    )?;
    Ok(())
}

/// Answers `request` at `now`.
pub fn answer(
    conn: &mut Connection,
    request: &ProtectionRequest,
    now: Timestamp,
) -> Result<ProtectionReply> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let ticket = tickets::load(&tx, request.ticket.as_str())?
        .map_or_else(|| request.ticket.as_str().to_owned(), |t| t.id.to_string());
    let mut all = Vec::new();
    match &request.step {
        ProtectionStep::Lost => {
            let lost = lost(&tx, &ticket, now)? + 1;
            let starts_again = lost == 1 || lost % LOST_LANDINGS == 0;
            tx.execute(
                "INSERT INTO landing_conflicts (ticket, lost, last_at) VALUES (?1, ?2, ?3)
                 ON CONFLICT(ticket) DO UPDATE
                 SET lost = excluded.lost, last_at = excluded.last_at,
                     protected_s = CASE WHEN ?4 THEN 0 ELSE protected_s END",
                params![ticket, lost, now.to_string(), starts_again],
            )?;
        }
        ProtectionStep::Count => {}
        ProtectionStep::Protect { landing, commit } => {
            settle(&tx, now)?;
            if lost(&tx, &ticket, now)? >= LOST_LANDINGS {
                // Another landing of the ticket ended without saying so.
                let landing = landing.to_string();
                end(&tx, now, |row| {
                    row.ticket == ticket && row.landing != landing
                })?;
                tx.execute(
                    "INSERT INTO protected_landings
                         (ticket, landing, commit_sha, asked_at, seen_at)
                     VALUES (?1, ?2, ?3, ?4, ?4)
                     ON CONFLICT(ticket) DO UPDATE
                     SET commit_sha = excluded.commit_sha, seen_at = excluded.seen_at",
                    params![ticket, landing, commit.as_str(), now.to_string()],
                )?;
                settle(&tx, now)?;
            }
        }
        ProtectionStep::End { landing } => {
            let landing = landing.to_string();
            end(&tx, now, |row| {
                row.ticket == ticket && row.landing == landing
            })?;
            settle(&tx, now)?;
        }
        ProtectionStep::Look => {
            settle(&tx, now)?;
            if !never_waits(&tx, &ticket, now)? {
                all = current(&tx, now)?;
                if let Some(own) = all.iter().position(|other| other.ticket.as_str() == ticket) {
                    all.truncate(own);
                }
            }
        }
    }
    let lost = lost(&tx, &ticket, now)?;
    tx.commit()?;
    Ok(ProtectionReply {
        lost,
        protected: all.first().cloned(),
        all,
    })
}

/// Forgets the conflicts of a ticket that landed, whether or not the landing closed it.
pub fn forget(conn: &Connection, ticket: &str) -> Result<()> {
    conn.execute("DELETE FROM landing_conflicts WHERE ticket = ?1", [ticket])?;
    conn.execute("DELETE FROM protected_landings WHERE ticket = ?1", [ticket])?;
    Ok(())
}

/// The landings `ticket` lost to conflicts that still count.
fn lost(conn: &Connection, ticket: &str, now: Timestamp) -> Result<u32> {
    let since = now.plus_seconds(-LOST_KEPT_S).to_string();
    Ok(conn
        .query_row(
            "SELECT lost FROM landing_conflicts WHERE ticket = ?1 AND last_at > ?2",
            params![ticket, since],
            |row| row.get(0),
        )
        .optional()?
        .unwrap_or(0))
}

/// Whether a landing of `ticket` has asked for protection and has not ended.
pub fn asked(conn: &Connection, ticket: &str) -> Result<bool> {
    Ok(conn
        .query_row(
            "SELECT 1 FROM protected_landings WHERE ticket = ?1",
            [ticket],
            |_| Ok(()),
        )
        .optional()?
        .is_some())
}

/// A row of `protected_landings`, with the seconds that the ticket's earlier landings were
/// protected.
struct Asking {
    ticket: String,
    landing: String,
    commit: String,
    seen: Timestamp,
    began: Option<Timestamp>,
    earlier_s: f64,
}

impl Asking {
    /// How many seconds the ticket's landings have been protected by `now`, this one included. A
    /// landing that stopped asking was protected until the hub ceased to believe in it.
    fn protected_s(&self, now: Timestamp) -> f64 {
        let until = now.min(self.seen.plus_seconds(PROTECTION_TTL_S));
        let own = self.began.map_or(0.0, |began| until.seconds_since(began));
        self.earlier_s + own.max(0.0)
    }
}

/// Every landing that asks for protection, the one that asked first at the front.
fn asking(conn: &Connection) -> Result<Vec<Asking>> {
    let mut query = conn.prepare(
        "SELECT p.ticket, p.landing, p.commit_sha, p.seen_at, p.began_at,
                COALESCE(c.protected_s, 0)
         FROM protected_landings p LEFT JOIN landing_conflicts c ON c.ticket = p.ticket
         ORDER BY p.asked_at, p.ticket",
    )?;
    let mut rows = query.query([])?;
    let mut asking = Vec::new();
    while let Some(row) = rows.next()? {
        let began: Option<String> = row.get(4)?;
        asking.push(Asking {
            ticket: row.get(0)?,
            landing: row.get(1)?,
            commit: row.get(2)?,
            seen: parse("seen_at", &row.get::<_, String>(3)?)?,
            began: began.map(|at| parse("began_at", &at)).transpose()?,
            earlier_s: row.get(5)?,
        });
    }
    Ok(asking)
}

/// Ends the landings that `ended` picks, and counts how long each was protected for its ticket.
fn end(conn: &Connection, now: Timestamp, ended: impl Fn(&Asking) -> bool) -> Result<()> {
    for row in asking(conn)?.iter().filter(|row| ended(row)) {
        conn.execute(
            "UPDATE landing_conflicts SET protected_s = ?2 WHERE ticket = ?1",
            params![row.ticket, row.protected_s(now)],
        )?;
        conn.execute(
            "DELETE FROM protected_landings WHERE ticket = ?1",
            [&row.ticket],
        )?;
    }
    Ok(())
}

/// Ends the landings that stopped asking, and begins the protection of the oldest ones that have
/// had none, and whose tickets have time left, while fewer than [`PROTECTED_AT_ONCE`] landings
/// are protected.
fn settle(conn: &Connection, now: Timestamp) -> Result<()> {
    end(conn, now, |row| {
        now.seconds_since(row.seen) >= PROTECTION_TTL_S
    })?;
    let free = PROTECTED_AT_ONCE.saturating_sub(current(conn, now)?.len());
    let waits = |row: &Asking| row.began.is_none() && row.earlier_s < PROTECTED_S;
    let rows = asking(conn)?;
    for row in rows.iter().filter(|row| waits(row)).take(free) {
        conn.execute(
            "UPDATE protected_landings SET began_at = ?2 WHERE ticket = ?1",
            params![row.ticket, now.to_string()],
        )?;
    }
    Ok(())
}

/// The landings protected at `now`, the one that asked first at the front. One whose time is over
/// stays in the table without protection until it ends, so that it does not get another turn.
fn current(conn: &Connection, now: Timestamp) -> Result<Vec<ProtectedLanding>> {
    asking(conn)?
        .iter()
        .filter(|row| row.began.is_some() && row.protected_s(now) < PROTECTED_S)
        .map(|row| {
            Ok(ProtectedLanding {
                ticket: parse("ticket", &row.ticket)?,
                commit: parse("commit", &row.commit)?,
            })
        })
        .collect()
}

/// Whether a landing of `ticket` pushes whatever is protected.
fn never_waits(conn: &Connection, ticket: &str, now: Timestamp) -> Result<bool> {
    if emergency::in_force(conn, now)?.is_some() {
        return Ok(true);
    }
    let labels = [
        REGRESSION_LABEL,
        TRAIN_REPAIR_LABEL,
        TRAIN_ADAPTATION_LABEL,
        INCIDENT_LABEL,
        JUSTICIAR_LABEL,
    ];
    Ok(tickets::load(conn, ticket)?.is_some_and(|t| {
        t.labels
            .iter()
            .any(|label| labels.contains(&label.as_str()))
    }))
}

#[cfg(test)]
#[path = "landing_protection_tests.rs"]
mod tests;
