//! A repair can reach staging under another ticket before its adaptation lands.
//! Keep the adaptation pending until a verifier sees that landing in staging history.

use ignite_core::ids::{Commit, TicketId};
use ignite_core::protocol::tickets::{Status, Ticket};
use ignite_core::tipround::shared::train::{ADAPTATION_KEY, Disposition};
use rusqlite::{Connection, Transaction, params};

use super::{list, reject, restoration, sql_id};
use crate::Result;
use crate::hub::{results::parse, tickets};

/// The repair that `owner` still has to deliver to `staging`. Its train may be complete, with
/// the adaptation left to the next one (see `owed`).
fn pending(conn: &Connection, owner: &TicketId) -> Result<Option<Disposition>> {
    Ok(list(
        conn,
        "SELECT disposition_json FROM train_dispositions
         WHERE json_extract(disposition_json,'$.staging.adaptation')=?1 ORDER BY train",
        [owner.as_str()],
    )?
    .into_iter()
    .next())
}

pub(super) fn replacement(conn: &Connection, d: &Disposition) -> Result<Option<Commit>> {
    let sha: Option<String> = conn.query_row(
        "SELECT replacement FROM train_dispositions WHERE train=?1 AND source=?2",
        params![sql_id(d.pin.train.0)?, d.source.as_str()],
        |r| r.get(0),
    )?;
    sha.map(|s| parse("adaptation receipt", &s)).transpose()
}

/// Whether `owner` still has to deliver the repair `source` to `staging`.
pub(super) fn owns(conn: &Connection, source: &Commit, owner: &TicketId) -> Result<bool> {
    Ok(pending(conn, owner)?.is_some_and(|d| d.source == *source))
}

fn missing(owner: &TicketId) -> crate::StoreError {
    reject(&format!(
        "{owner} must deliver a release repair to staging. Run `ignite land` or, if another \
         ticket already landed the repair, `ignite close -m \"<reason>\" --replaced-by <commit>`."
    ))
}

/// A ticket batch can close an adaptation without going through the worker's close route.
pub(in crate::hub) fn guard_close(conn: &Connection, ticket: &Ticket) -> Result<()> {
    if ticket.landed_at.is_none()
        && ticket.metadata.contains_key(ADAPTATION_KEY)
        && let Some(d) = pending(conn, &ticket.id)?
        && replacement(conn, &d)?.is_none()
    {
        return Err(missing(&ticket.id));
    }
    Ok(())
}

pub(super) fn close(tx: &Transaction<'_>, owner: &TicketId, fix: Option<&Commit>) -> Result<()> {
    if let Some(d) = pending(tx, owner)? {
        record(tx, &d, fix.ok_or_else(|| missing(owner))?)?;
    }
    Ok(())
}

/// Recover an adaptation closed before the hub required a replacement. A corrected
/// nomination is possible until a verifier confirms the receipt in the integration range.
pub(super) fn nominate(
    tx: &Transaction<'_>,
    source: &Commit,
    receipt: &Commit,
    owner: &TicketId,
) -> Result<()> {
    let d = pending(tx, owner)?
        .filter(|d| &d.source == source)
        .ok_or_else(|| reject("the ticket does not own this pending staging adaptation"))?;
    if !tickets::load(tx, owner.as_str())?
        .is_some_and(|t| t.status == Status::Closed && t.landed_at.is_none())
    {
        return Err(reject("the adaptation must be closed without a landing"));
    }
    record(tx, &d, receipt)
}

fn record(tx: &Transaction<'_>, d: &Disposition, fix: &Commit) -> Result<()> {
    let (_, receipt) = restoration::landing_of(tx, fix)?;
    let train = sql_id(d.pin.train.0)?;
    if restoration::accepted_at(tx, &receipt)?.is_none()
        || tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM train_groups WHERE train=?1 AND receipt=?2)",
            params![train, receipt.as_str()],
            |r| r.get::<_, bool>(0),
        )?
    {
        return Err(reject(&format!(
            "{receipt} must be an accepted staging landing outside the train's cut"
        )));
    }
    tx.execute(
        "UPDATE train_dispositions SET replacement=?1 WHERE train=?2 AND source=?3",
        params![receipt.as_str(), train, d.source.as_str()],
    )?;
    Ok(())
}
