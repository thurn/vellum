//! Moving one check off a regression ticket onto another ticket (`POST /regressions/move`).
//!
//! The hub groups failing checks onto few regression tickets, so one ticket can hold a check
//! that a different landing broke. A worker who splits such a check out by filing a ticket of
//! its own must also move the check's row in `regressions`: while the row still named the old
//! ticket, each later failure of the check reopened the old ticket ("The check still fails
//! after the fix") and the landing gate listed the check as known-failing under it, so the old
//! ticket could never stay closed.
//!
//! A move points the row at the target, reopens a row marked fixed, and records the move on
//! both tickets. The target gets the `regression` and `check:<family>` labels, so dispatch
//! treats it as a regression, and [`ADDED_KEY`], so that only tips seen after the move can
//! settle it (see [`super::resolution`]).
//! The source keeps its other checks and settles once they pass. Moving a check onto the ticket
//! that already holds it changes nothing, so a repeated request is harmless.
//!
//! A worker may have released the source with `ignite release --hold-until <target>` because
//! the check was the same failure the target was already fixing. Once that check is on the
//! target, the source no longer waits for the target, so the move ends that hold in the same
//! transaction. Before it did, the source stayed held for up to a day (the hold's limit,
//! [`TICKET_HOLD_LASTS_S`](crate::upkeep::freeze_holds::TICKET_HOLD_LASTS_S)) while no worker
//! was offered its other checks, and `master` and every ticket waiting on the source waited
//! with it. A hold that names any other ticket stays.

use std::collections::BTreeMap;

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde_json::json;

use ignite_core::ids::{CheckName, TicketId};
use ignite_core::protocol::tickets::{
    BatchRequest, Operation, Status, Ticket, TicketFields, TicketType,
};
use ignite_core::time::Timestamp;
use ignite_store::hub::batch::{self, BatchOutcome};
use ignite_store::hub::{cycles, ticket_operations, tickets, tips};
use ignite_store::{Result, StoreError};

use super::{ADDED_KEY, routing};
use crate::upkeep::filing::Author;
use crate::upkeep::freeze_holds::HOLD_TICKET;

/// What a move did: the ticket the check was on and the ticket it is on now. They are equal
/// when the check was already on the target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moved {
    pub from: TicketId,
    pub to: TicketId,
}

/// Moves `check`'s regression onto the ticket `target` names (an ID or an alias). Refused when
/// the check has no regression, the target does not exist, is closed, is landing or is an epic
/// or milestone, or the target depends on the source closing first.
pub fn move_check(
    conn: &mut Connection,
    author: Author,
    check: &CheckName,
    target: &str,
    now: Timestamp,
) -> Result<Moved> {
    let mut tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let from: String = tx
        .query_row(
            "SELECT ticket FROM regressions WHERE check_name = ?1",
            params![check.as_str()],
            |row| row.get(0),
        )
        .optional()?
        .ok_or_else(|| StoreError::Rejected(format!("{check} has no regression ticket")))?;
    let to = tickets::resolve(&tx, target)?
        .ok_or_else(|| StoreError::Rejected(format!("no ticket {target}")))?;
    let from: TicketId = from
        .parse()
        .map_err(|error| StoreError::Invalid(format!("ticket ID {from:?}: {error}")))?;
    if from == to {
        return Ok(Moved { from, to });
    }
    let loaded = tickets::load(&tx, to.as_str())?
        .ok_or_else(|| StoreError::Rejected(format!("no ticket {to}")))?;
    accepts(&tx, &loaded, check, now)?;
    // A newly filed follow-up can inherit an edge to the ticket its filer holds.
    // Moving the check would leave its new owner unable to start the repair.
    if cycles::waits_for(&tx, to.as_str(), from.as_str())? {
        return Err(StoreError::Rejected(format!(
            "{to} waits for {from} to close. Keep the repair on {from} or move {check} to a \
             ticket that can start before {from} closes. Use --independent when filing a split."
        )));
    }
    transfer(&tx, check, &from, &to)?;
    let remaining = remaining(&tx, from.as_str())?;
    let left = if remaining.is_empty() {
        "No other failing check is on this ticket.".to_owned()
    } else {
        format!(
            "This ticket is done when its other checks pass: {}.",
            remaining.join(", ")
        )
    };
    let mut ops = vec![
        Operation::Comment {
            id: to.to_string(),
            text: format!(
                "{actor} moved the failing check {check} here from {from}. A later failure of \
                 {check} reopens this ticket, not {from}.",
                actor = author.actor
            ),
        },
        Operation::Update {
            id: to.to_string(),
            set: None,
            add_labels: vec!["regression".to_owned(), format!("check:{}", check.family())],
            remove_labels: Vec::new(),
            set_meta: BTreeMap::from([(ADDED_KEY.to_owned(), json!(now.to_string()))]),
            unset_meta: Vec::new(),
        },
        Operation::Comment {
            id: from.to_string(),
            text: format!(
                "{actor} moved the failing check {check} to {to}. {left}",
                actor = author.actor
            ),
        },
    ];
    ops.extend(routing::refresh(&tx, &loaded)?);
    if let Some(source) = tickets::load(&tx, from.as_str())? {
        if source.status != Status::Closed && !remaining.is_empty() {
            ops.extend(routing::refresh(&tx, &source)?);
        }
        if holds_for(&source.metadata, &to) {
            ops.extend(end_hold(&from, &to, check, &remaining));
        }
    }
    let request = BatchRequest {
        preconditions: Vec::new(),
        ops,
    };
    match batch::apply_in(&mut tx, &request, author.actor, author.machine, now)? {
        BatchOutcome::Applied(_) => {}
        BatchOutcome::Conflict(conflict) => {
            return Err(StoreError::Rejected(format!(
                "moving {check} to {to} conflicted at operation {}",
                conflict.failed
            )));
        }
    }
    tx.commit()?;
    Ok(Moved { from, to })
}

/// Refuses a move onto `target` when nobody could fix `check` there: the ticket is closed, is an
/// epic or milestone, or is landing.
fn accepts(conn: &Connection, target: &Ticket, check: &CheckName, now: Timestamp) -> Result<()> {
    let to = &target.id;
    if target.status == Status::Closed {
        return Err(StoreError::Rejected(format!(
            "{to} is closed; reopen it before moving {check} onto it"
        )));
    }
    // No worker can claim an epic while it has open children, so a check moved onto one had
    // nobody to fix it: the epic sat unclaimed and the hub reported its regression as stalled.
    if matches!(target.ticket_type, TicketType::Epic | TicketType::Milestone) {
        return Err(StoreError::Rejected(format!(
            "{to} is an epic, which no worker can claim; move {check} onto one of its \
             children instead"
        )));
    }
    // The landing's gate has already chosen the checks it runs, and the ticket could not close
    // while the moved check still failed.
    if ticket_operations::landing(conn, to.as_str(), now)? {
        return Err(StoreError::Rejected(format!(
            "{to} is landing and takes no new check; move {check} onto another ticket, or try \
             again when the landing ends"
        )));
    }
    Ok(())
}

/// Keep the original ticket's OS as proof for a legacy row. A move to an open
/// ticket also restores ownership of a check previously marked fixed.
fn transfer(conn: &Connection, check: &CheckName, from: &TicketId, to: &TicketId) -> Result<()> {
    conn.execute(
        "UPDATE regressions SET ticket = ?2,
            platform = coalesce(platform, (SELECT needs_os FROM tickets WHERE id = ?3)),
            state = CASE WHEN state = ?4 THEN ?5 ELSE state END
         WHERE check_name = ?1",
        params![
            check.as_str(),
            to.as_str(),
            from.as_str(),
            tips::FIXED,
            tips::REOPENED
        ],
    )?;
    Ok(())
}

/// Whether a ticket's metadata marks it held until `target` closes.
fn holds_for(metadata: &BTreeMap<String, serde_json::Value>, target: &TicketId) -> bool {
    metadata
        .get(HOLD_TICKET)
        .and_then(serde_json::Value::as_str)
        == Some(target.as_str())
}

/// The operations that end the source's hold until the target closes, as
/// `freeze_holds::sync` ends one whose blocker closed: clear `defer_until` and the mark, and say
/// why on the source.
fn end_hold(
    from: &TicketId,
    to: &TicketId,
    check: &CheckName,
    remaining: &[String],
) -> [Operation; 2] {
    let rest = if remaining.is_empty() {
        "It has no other failing check.".to_owned()
    } else {
        format!("Its other checks remain on it: {}.", remaining.join(", "))
    };
    [
        Operation::Comment {
            id: from.to_string(),
            text: format!(
                "The hold from `ignite release --hold-until {to}` ended, because the check it \
                 waited on, {check}, moved to {to}. {rest}"
            ),
        },
        Operation::Update {
            id: from.to_string(),
            set: Some(TicketFields {
                defer_until: Some(None),
                ..TicketFields::default()
            }),
            add_labels: Vec::new(),
            remove_labels: Vec::new(),
            set_meta: BTreeMap::new(),
            unset_meta: vec![HOLD_TICKET.to_owned()],
        },
    ]
}

/// The checks still on `ticket` whose regression is active (neither fixed nor retired).
fn remaining(conn: &Connection, ticket: &str) -> Result<Vec<String>> {
    let mut select = conn.prepare(
        "SELECT check_name FROM regressions WHERE ticket = ?1 AND state IN (?2, ?3)
         ORDER BY check_name",
    )?;
    let names = select
        .query_map(
            params![
                ticket,
                ignite_store::hub::tips::OPEN,
                ignite_store::hub::tips::REOPENED
            ],
            |row| row.get(0),
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(names)
}

#[cfg(test)]
#[path = "moving_tests.rs"]
mod tests;
