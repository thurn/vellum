//! Track the original receipt until verified delivery or owned deferral. The
//! promotion and reconciliation observations advance the receipt in the same
//! transactions as the train, so a restart cannot reset its age.

use std::collections::BTreeSet;

use ignite_core::ids::{Commit, TicketId};
use ignite_core::protocol::tickets::Status;
use ignite_core::time::{Timestamp, next_pacific_boundary};
use ignite_core::tipround::AcceptedLanding;
use ignite_core::tipround::shared::train::{
    BranchDecision, BranchDisposition, Disposition, Phase, TrainId,
};
use rusqlite::{Connection, Transaction, params};
use serde::{Deserialize, Serialize};

use super::{Shipment, decode, groups, json, parse, sql_id};
use crate::Result;
use crate::hub::{meta, tickets};

pub(crate) const CURSOR: &str = "train_schedule";

#[derive(Default, Serialize, Deserialize)]
pub(crate) struct Cursor {
    pub(crate) boundary: Option<Timestamp>,
    pub(crate) reconciled: Option<(Timestamp, Commit, Commit)>,
}

/// The first scheduled cut that could take the oldest waiting receipt.
/// Train IDs advance only when a cut reserves its membership, so a missed
/// cut and its eventual train can share the same recovery ticket.
pub struct WaitingCut {
    pub train: TrainId,
    pub receipt: Commit,
    pub boundary: Timestamp,
    pub available_at: Timestamp,
}

pub fn waiting_cut(conn: &Connection, interval_hours: u32) -> Result<Option<WaitingCut>> {
    let last = super::latest(conn)?;
    if last
        .as_ref()
        .is_some_and(|l| l.record.phase != Phase::Complete)
    {
        return Ok(None);
    }
    let Some(receipt) = oldest(conn, false)? else {
        return Ok(None);
    };
    let cursor = meta::get::<Cursor>(conn, CURSOR)?.unwrap_or_default();
    // A receipt at the boundary qualifies unless a poll already handled
    // that slot. With no activation poll, wait for a scheduled slot too.
    let before = Timestamp::from_millis(receipt.accepted_at.millis() - 1);
    let boundary = next_pacific_boundary(
        cursor.boundary.map_or(before, |b| b.max(before)),
        interval_hours,
    );
    let available_at = cursor
        .reconciled
        .map_or(boundary, |(at, _, _)| at.max(boundary));
    Ok(Some(WaitingCut {
        train: TrainId(last.map_or(1, |l| l.record.pin.train.0 + 1)),
        receipt: receipt.commit,
        boundary,
        available_at,
    }))
}

const COHORT: &str = "train_frozen_receipts";

/// SQL predicate matching a pending `candidate_receipts` row that was excluded by a train that
/// promoted (and has not been superseded by a non-excluded disposition in a later train).
const EXCLUDED_BY_PROMOTED_TRAIN: &str = "EXISTS (
    SELECT 1 FROM train_dispositions d
    JOIN train_records r ON r.id = d.train
    WHERE d.source = candidate_receipts.commit_sha
      AND d.excluded != 0
      AND json_extract(r.record_json, '$.phase') IN ('reconciling', 'complete')
      AND NOT EXISTS (
          SELECT 1 FROM train_dispositions newer
          WHERE newer.source = d.source AND newer.train > d.train AND newer.excluded = 0
      )
)";

/// A pending receipt that a promoted train already excluded, along with the exclusion's train
/// and owner ticket.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExcludedReceipt {
    pub landing: AcceptedLanding,
    pub train: TrainId,
    pub owner: TicketId,
    pub owner_closed: bool,
}

#[derive(Serialize, Deserialize)]
struct Cohort {
    since: Timestamp,
    receipts: BTreeSet<Commit>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    train: Option<TrainId>,
}

/// Records the cohort of a freeze declared at `since`: the unexcluded unshipped receipts accepted
/// at or before `overdue_at`, which had already waited the freeze's threshold. Receipts excluded
/// by a promoted train are omitted so an orphaned exclusion cannot keep a freeze from lifting.
/// When the freeze was triggered by an overdue active train with no overdue unexcluded receipts,
/// `active_train` is stored so the freeze waits for that train to complete.
pub fn freeze(
    tx: &Transaction<'_>,
    since: Timestamp,
    overdue_at: Timestamp,
    active_train: Option<TrainId>,
) -> Result<()> {
    let sql = format!(
        "SELECT commit_sha,accepted_at FROM candidate_receipts
         WHERE train_pending > 0 AND NOT ({EXCLUDED_BY_PROMOTED_TRAIN})"
    );
    let mut query = tx.prepare(&sql)?;
    let mut rows = query.query([])?;
    let mut receipts = BTreeSet::new();
    while let Some(row) = rows.next()? {
        let accepted_at: Timestamp = parse("landing acceptance", &row.get::<_, String>(1)?)?;
        if accepted_at <= overdue_at {
            receipts.insert(parse("landing receipt", &row.get::<_, String>(0)?)?);
        }
    }
    let train = receipts.is_empty().then_some(active_train).flatten();
    meta::put(
        tx,
        COHORT,
        &Cohort {
            since,
            receipts,
            train,
        },
    )
}

pub fn caught_up(conn: &Connection, since: Timestamp) -> Result<bool> {
    let Some(cohort) = meta::get::<Cohort>(conn, COHORT)?.filter(|c| c.since == since) else {
        // A freeze declared before train activation has only a receipt cutoff.
        return Ok(oldest(conn, true)?.is_none_or(|r| r.accepted_at > since));
    };
    let receipts_pending = !cohort.receipts.is_empty()
        && conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM candidate_receipts WHERE train_pending > 0
             AND commit_sha IN (SELECT value FROM json_each(?1)))",
            [json(&cohort.receipts)?],
            |row| row.get::<_, bool>(0),
        )?;
    let train_pending = match cohort.train {
        Some(id) => super::record(conn, id)?.is_some_and(|r| r.phase != Phase::Complete),
        None => false,
    };
    Ok(!receipts_pending && !train_pending)
}

pub(crate) fn urgent(
    conn: &Connection,
    since: Timestamp,
    waiting: &[AcceptedLanding],
) -> Result<bool> {
    let cohort = meta::get::<Cohort>(conn, COHORT)?.filter(|c| c.since == since);
    Ok(waiting.iter().any(|r| match &cohort {
        Some(cohort) => cohort.receipts.contains(&r.commit),
        None => r.accepted_at <= since,
    }))
}

// NULL is a receipt whose presence in staging has not been established in train
// mode. A receipt is at 1 while it waits for release, at 2 while it waits for
// reconciliation, and stays at 0 once reconciled.
pub(crate) fn track<'a>(
    tx: &Transaction<'_>,
    receipts: impl Iterator<Item = &'a Commit>,
) -> Result<()> {
    tx.execute(
        "UPDATE candidate_receipts SET train_pending=1
         WHERE train_pending IS NULL AND accepted_at IS NOT NULL
           AND commit_sha IN (SELECT value FROM json_each(?1))",
        [json(&receipts.collect::<Vec<_>>())?],
    )?;
    Ok(())
}

/// A new freeze uses unshipped receipts. A freeze already in force also waits
/// for the reconciliation of the receipts its promotion accounted for.
pub fn oldest(conn: &Connection, include_reconciling: bool) -> Result<Option<AcceptedLanding>> {
    oldest_matching(
        conn,
        "SELECT commit_sha,accepted_at FROM candidate_receipts
         WHERE train_pending > 0 AND train_pending <= ?1",
        [if include_reconciling { 2 } else { 1 }],
    )
}

/// The oldest unshipped receipt that has not been excluded by a promoted train.
pub fn oldest_unexcluded(conn: &Connection) -> Result<Option<AcceptedLanding>> {
    let sql = format!(
        "SELECT commit_sha,accepted_at FROM candidate_receipts
         WHERE train_pending = 1 AND NOT ({EXCLUDED_BY_PROMOTED_TRAIN})"
    );
    oldest_matching(conn, &sql, [])
}

/// The oldest pending receipt that a promoted train already excluded (for example because its
/// owner ticket closed before promotion so [`confirmed_exclusion`] rejected it).
pub fn oldest_excluded(conn: &Connection) -> Result<Option<ExcludedReceipt>> {
    let sql = format!(
        "SELECT commit_sha,accepted_at FROM candidate_receipts
         WHERE train_pending = 1 AND ({EXCLUDED_BY_PROMOTED_TRAIN})"
    );
    let Some(landing) = oldest_matching(conn, &sql, [])? else {
        return Ok(None);
    };
    let (train, disposition_json): (i64, String) = conn.query_row(
        "SELECT d.train, d.disposition_json FROM train_dispositions d
         JOIN train_records r ON r.id = d.train
         WHERE d.source = ?1 AND d.excluded != 0
           AND json_extract(r.record_json, '$.phase') IN ('reconciling', 'complete')
         ORDER BY d.train DESC LIMIT 1",
        [landing.commit.as_str()],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let decision: Disposition = decode(&disposition_json)?;
    let owner_closed = tickets::load(conn, decision.owner.as_str())?
        .is_none_or(|ticket| ticket.status == Status::Closed);
    Ok(Some(ExcludedReceipt {
        landing,
        train: TrainId(train as u64),
        owner: decision.owner,
        owner_closed,
    }))
}

/// Whether `commit` is still pending release or reconciliation in train mode.
pub fn is_pending(conn: &Connection, commit: &str) -> Result<bool> {
    Ok(conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM candidate_receipts
         WHERE commit_sha = ?1 AND train_pending > 0)",
        [commit],
        |row| row.get(0),
    )?)
}

fn oldest_matching(
    conn: &Connection,
    sql: &str,
    args: impl rusqlite::Params,
) -> Result<Option<AcceptedLanding>> {
    let mut query = conn.prepare(sql)?;
    let mut rows = query.query(args)?;
    let mut oldest: Option<AcceptedLanding> = None;
    while let Some(row) = rows.next()? {
        let commit = parse("landing receipt", &row.get::<_, String>(0)?)?;
        let accepted_at = parse("landing acceptance", &row.get::<_, String>(1)?)?;
        if oldest
            .as_ref()
            .is_none_or(|r| (accepted_at, &commit) < (r.accepted_at, &r.commit))
        {
            oldest = Some(AcceptedLanding {
                commit,
                accepted_at,
            });
        }
    }
    Ok(oldest)
}

pub(super) fn promoted(tx: &Transaction<'_>, shipment: &Shipment) -> Result<()> {
    let mut update = tx.prepare_cached(
        "UPDATE candidate_receipts SET train_pending=2 WHERE commit_sha=?1 AND train_pending=1",
    )?;
    for group in groups(tx, shipment.train)? {
        if shipment.decisions.iter().all(|entry| {
            entry.disposition.source != group.receipt
                || (!entry.excluded
                    && matches!(
                        entry.disposition.train,
                        BranchDisposition::Retained | BranchDisposition::IntentionalDifference(_)
                    ))
        }) {
            update.execute([group.receipt.as_str()])?;
        }
    }
    for entry in &shipment.decisions {
        let decision = &entry.disposition;
        let delivered = !entry.excluded
            && (decision.verified_replacement.is_some()
                || matches!(
                    decision.train,
                    BranchDisposition::Applied(_) | BranchDisposition::Equivalent(_)
                ));
        if delivered || (entry.excluded && confirmed_exclusion(tx, entry)?) {
            update.execute([decision.source.as_str()])?;
        }
    }
    Ok(())
}

fn confirmed_exclusion(tx: &Transaction<'_>, entry: &BranchDecision) -> Result<bool> {
    let decision = &entry.disposition;
    let BranchDisposition::Removed(removed) = &decision.train else {
        return Ok(false);
    };
    if !tickets::load(tx, decision.owner.as_str())?
        .is_some_and(|owner| owner.status != Status::Closed)
    {
        return Ok(false);
    }
    // The journal names the first receipt of an undo. The disposition names
    // this receipt and the generation in which the same undo removed it.
    Ok(tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM train_effects WHERE train=?1 AND generation=?2
         AND (json_type(operation, '$.exclude')='text' OR json_type(operation, '$.revert_train')='text')
         AND json_extract(effect_json, '$.finalized_at') IS NOT NULL
         AND json_extract(effect_json, '$.observed.remote')=?3
         AND json_extract(effect_json, '$.intent.target')=?3)",
        params![
            sql_id(decision.pin.train.0)?,
            sql_id(decision.pin.generation)?,
            removed.as_str(),
        ],
        |row| row.get(0),
    )?)
}

pub(super) fn reconciled(tx: &Transaction<'_>) -> Result<()> {
    // There is only one unreconciled promotion at a time.
    tx.execute(
        "UPDATE candidate_receipts SET train_pending=0 WHERE train_pending=2",
        [],
    )?;
    Ok(())
}
