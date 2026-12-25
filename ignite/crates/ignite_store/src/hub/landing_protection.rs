//! The landings that rebase conflicts ended, and the landings the hub protects from them (see
//! [`ignite_core::protocol::hub::ProtectionRequest`]).
//!
//! - `landing_conflicts` counts a ticket's landings that a conflict ended. A trigger deletes the
//!   row when the ticket closes, a landing deletes it, and it counts for nothing
//!   [`LOST_KEPT_S`] after the last conflict.
//! - `protected_landings` holds the landings that asked for protection, at most one per ticket.
//!   The [`PROTECTED_AT_ONCE`] that asked first are protected, each for at most [`PROTECTED_S`].
//!   The next one's time begins when one of them ends.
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
            tx.execute(
                "INSERT OR REPLACE INTO landing_conflicts (ticket, lost, last_at)
                 VALUES (?1, ?2, ?3)",
                params![ticket, lost, now.to_string()],
            )?;
        }
        ProtectionStep::Count => {}
        ProtectionStep::Protect { landing, commit } => {
            settle(&tx, now)?;
            if lost(&tx, &ticket, now)? >= LOST_LANDINGS {
                // Another landing of the ticket ended without saying so.
                tx.execute(
                    "DELETE FROM protected_landings WHERE ticket = ?1 AND landing != ?2",
                    params![ticket, landing.to_string()],
                )?;
                tx.execute(
                    "INSERT INTO protected_landings
                         (ticket, landing, commit_sha, asked_at, seen_at)
                     VALUES (?1, ?2, ?3, ?4, ?4)
                     ON CONFLICT(ticket) DO UPDATE
                     SET commit_sha = excluded.commit_sha, seen_at = excluded.seen_at",
                    params![
                        ticket,
                        landing.to_string(),
                        commit.as_str(),
                        now.to_string()
                    ],
                )?;
                settle(&tx, now)?;
            }
        }
        ProtectionStep::End { landing } => {
            tx.execute(
                "DELETE FROM protected_landings WHERE ticket = ?1 AND landing = ?2",
                params![ticket, landing.to_string()],
            )?;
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

/// Drops the landings that stopped asking, and begins the protection of the oldest ones that have
/// had none while fewer than [`PROTECTED_AT_ONCE`] landings are protected.
fn settle(conn: &Connection, now: Timestamp) -> Result<()> {
    conn.execute(
        "DELETE FROM protected_landings WHERE seen_at <= ?1",
        [now.plus_seconds(-PROTECTION_TTL_S).to_string()],
    )?;
    let free = PROTECTED_AT_ONCE.saturating_sub(current(conn, now)?.len());
    conn.execute(
        "UPDATE protected_landings SET began_at = ?1 WHERE ticket IN (
             SELECT ticket FROM protected_landings WHERE began_at IS NULL
             ORDER BY asked_at, ticket LIMIT ?2)",
        params![now.to_string(), i64::try_from(free).unwrap_or(0)],
    )?;
    Ok(())
}

/// The landings protected at `now`, the one that asked first at the front. One whose time is over
/// stays in the table without protection until it ends, so that it does not get another turn.
fn current(conn: &Connection, now: Timestamp) -> Result<Vec<ProtectedLanding>> {
    let since = now.plus_seconds(-PROTECTED_S).to_string();
    let mut query = conn.prepare(
        "SELECT ticket, commit_sha FROM protected_landings WHERE began_at > ?1
         ORDER BY asked_at, ticket",
    )?;
    let rows = query
        .query_map([since], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<rusqlite::Result<Vec<(String, String)>>>()?;
    rows.into_iter()
        .map(|(ticket, commit)| {
            Ok(ProtectedLanding {
                ticket: parse("ticket", &ticket)?,
                commit: parse("commit", &commit)?,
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
