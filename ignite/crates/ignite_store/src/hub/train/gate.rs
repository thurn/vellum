//! What the landing gates of a train repair and of its staging adaptation run (see "Release
//! trains" in `docs/ignite.md`).

use std::collections::BTreeSet;

use ignite_core::ids::{CheckName, TicketId};
use ignite_core::protocol::hub::TrainGate;
use ignite_core::protocol::tickets::Status;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{ADAPTATION_KEY, TrainId};
use rusqlite::Connection;
use serde::Deserialize;

use super::repairs::{self, Target};
use super::{groups, reject, status, switch_offs};
use crate::Result;
use crate::hub::{candidate_round, tickets};

/// The part of an adaptation's metadata its gate reads.
#[derive(Deserialize)]
struct Adaptation {
    /// The repair's ticket.
    ticket: TicketId,
    train: TrainId,
    /// `None` when the replay's gate failed, which says nothing about where the fault is.
    #[serde(default)]
    conflicts: Option<Vec<String>>,
}

/// What the gate of `ticket` runs when the ticket repairs the active train or adapts a train's
/// repair to staging. `None` for every other ticket, and for an adaptation filed because the
/// replay's gate failed: its fault can be in any check, so it passes the ordinary gate.
pub fn terms(conn: &Connection, ticket: &TicketId, now: Timestamp) -> Result<Option<TrainGate>> {
    if let Target::Active(target) = repairs::target(conn, ticket)? {
        let train = target.pin.train;
        // Another open repair ticket owns its failures, so this repair cannot pass them.
        let others = failed(conn, train, |owner, open| owner != ticket && open)?;
        let mut witnesses = witnesses(conn, train, now)?;
        witnesses.retain(|check| !others.contains(check));
        return Ok(Some(TrainGate {
            failed: failed(conn, train, |owner, open| owner == ticket || !open)?,
            witnesses,
            conflicts: Vec::new(),
        }));
    }
    let Some(ticket) = tickets::load(conn, ticket.as_str())? else {
        return Ok(None);
    };
    let Some(adaptation) = ticket.metadata.get(ADAPTATION_KEY) else {
        return Ok(None);
    };
    let adaptation: Adaptation = serde_json::from_value(adaptation.clone())
        .map_err(|e| reject(&format!("the adaptation's metadata: {e}")))?;
    let Some(conflicts) = adaptation.conflicts else {
        return Ok(None);
    };
    Ok(Some(TrainGate {
        failed: failed(conn, adaptation.train, |owner, _| {
            *owner == adaptation.ticket
        })?,
        witnesses: Vec::new(),
        conflicts,
    }))
}

/// The checks that failed on `train`, or that it gave up on, whose repair ticket `counts`
/// accepts, given the ticket and whether it is open. Leaves out those switched off for the train.
fn failed(
    conn: &Connection,
    train: TrainId,
    counts: impl Fn(&TicketId, bool) -> bool,
) -> Result<Vec<CheckName>> {
    let off: BTreeSet<CheckName> = switch_offs::checks(conn, train)?.into_iter().collect();
    let mut checks = BTreeSet::new();
    for (owner, repair) in repairs::owners(conn, train)? {
        let open = tickets::load(conn, owner.as_str())?.is_some_and(|t| t.status != Status::Closed);
        if counts(&owner, open) {
            checks.extend(
                repair
                    .evidence
                    .into_iter()
                    .filter_map(|seen| seen.result.map(|key| key.check)),
            );
        }
    }
    Ok(checks.difference(&off).cloned().collect())
}

/// The displaced catches the next generation of `train` forces, unless it is past its deadline.
fn witnesses(conn: &Connection, train: TrainId, now: Timestamp) -> Result<Vec<CheckName>> {
    let settings = candidate_round::policy(conn)?.and_then(|policy| policy.train);
    if let Some(active) = status(conn)?.active
        && settings.is_some_and(|settings| settings.past_deadline(&active, now))
    {
        return Ok(Vec::new());
    }
    let commits: Vec<_> = groups(conn, train)?
        .into_iter()
        .flat_map(|group| group.commits)
        .collect();
    let mut checks = candidate_round::displaced(conn, &commits)?;
    checks.extend(repairs::displaced(conn, train)?);
    for off in switch_offs::checks(conn, train)? {
        checks.remove(&off);
    }
    Ok(checks.into_iter().collect())
}
