//! A slice is proposed from one read snapshot. Its leading ticket already
//! has a reservation. A competing reservation or change to readiness makes
//! the offer expire, leaving the worker its original single task.

use super::super::adaptive;
use super::{
    Connection, Result, Snapshot, TicketType, Timestamp, history, landed_files, resolved_files,
    tickets,
};
use ignite_core::dispatch::{MAX_BUNDLE, SliceMember};
use ignite_core::ids::Seq;
use ignite_core::protocol::hub::Claim;
use ignite_store::hub::{feed, fleet};

pub(in crate::routes::dispatch) struct Offer {
    seq: Seq,
    pub(in crate::routes::dispatch) members: Vec<SliceMember>,
}

pub(in crate::routes::dispatch) fn propose(
    conn: &Connection,
    claim: &Claim,
    now: Timestamp,
) -> Result<Option<Offer>> {
    if claim.code.is_none() || !claim.session.is_cli() || !adaptive::enabled(conn)? {
        return Ok(None);
    }
    // Companions are ordinary work. A checks-only machine keeps its single slot for a ticket
    // that holds `master` back or verifies a staging failure, and a fleet pause that admits
    // only such tickets admits no companion either.
    if super::chain_machine(conn, &claim.machine, now)?.is_none() {
        return Ok(None);
    }
    let tx = conn.unchecked_transaction()?;
    let Some(ticket) = tickets::load(&tx, claim.ticket.as_str())? else {
        return Ok(None);
    };
    if ticket.ticket_type != TicketType::Task
        || !ticket.labels.iter().any(|l| l.starts_with("slice:"))
    {
        return Ok(None);
    }
    let Some(parent) = ticket.parent.as_ref() else {
        return Ok(None);
    };
    let mut snapshot = Snapshot::load(&tx, now)?;
    snapshot
        .ready
        .retain(|id| id.parent().as_ref() == Some(parent));
    snapshot.reserved.remove(claim.ticket.as_str());
    let prior = history(&tx, claim.machine.as_str())?;
    let landed = landed_files(&tx)?;
    let ready = snapshot.ready_tickets(&tx, &prior, &landed, now, None)?;
    let Some(first) = ready
        .iter()
        .find(|t| t.id == claim.ticket && t.slice().is_some())
    else {
        return Ok(None);
    };
    let mut current = first;
    let mut members = Vec::new();
    loop {
        let Some(t) = tickets::load(&tx, current.id.as_str())? else {
            break;
        };
        if t.ticket_type != TicketType::Task
            || t.parent.as_ref() != Some(parent)
            || t.landed.is_some()
        {
            break;
        }
        let files = resolved_files(&current.files, &landed);
        if files.is_empty() || files.iter().any(|p| !ignite_core::dispatch::slice_path(p)) {
            break;
        }
        // Every member stays on one side of the Ignite source boundary, and no two
        // members plan the same file, so each commit can be reverted on its own.
        let ignite = |path: &String| path.starts_with("ignite/crates/");
        let side = members
            .first()
            .map_or_else(|| ignite(&files[0]), |m: &SliceMember| ignite(&m.files[0]));
        if files.iter().any(|path| ignite(path) != side)
            || members
                .iter()
                .any(|m| m.files.iter().any(|path| files.contains(path)))
        {
            break;
        }
        members.push(SliceMember {
            ticket: t.id,
            files,
        });
        if members.len() == MAX_BUNDLE {
            break;
        }
        let Some(next) = ready.iter().find(|t| current.adjacent_in_slice(t)) else {
            break;
        };
        current = next;
    }
    Ok((members.len() >= 2).then_some(Offer {
        seq: feed::current(&tx)?,
        members,
    }))
}

impl Offer {
    pub(in crate::routes::dispatch) fn current(&self, conn: &Connection) -> Result<bool> {
        if self.seq != feed::current(conn)? || !adaptive::enabled(conn)? {
            return Ok(false);
        }
        for companion in &self.members[1..] {
            let id = companion.ticket.as_str();
            if fleet::reservation_of(conn, id)?.is_some()
                || conn.query_row(
                    "SELECT EXISTS(SELECT 1 FROM dispatch_slices WHERE member=?1)",
                    [id],
                    |r| r.get::<_, bool>(0),
                )?
            {
                return Ok(false);
            }
        }
        Ok(true)
    }
}
