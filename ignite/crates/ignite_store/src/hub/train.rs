//! Persistent release trains. The hub runs each request in an immediate transaction
//! so authorization, journal updates and any related ticket writes commit together.
//! Commit the intent before touching Git. A new lease can inspect an unfinished
//! operation, but only the first insertion authorizes a push.

use std::collections::{BTreeMap, HashSet};

use ignite_core::config::Os;
use ignite_core::ids::{Commit, MachineId};
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{
    LandingGroup, Lease, Operation, Phase, Pin, Record, Rollback, Status, TrainId,
    VerificationBlock,
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Serialize, de::DeserializeOwned};

use super::results::parse;
use crate::{Result, StoreError};

pub(super) mod adaptation;
pub mod deadline;
pub(super) mod deferral;
mod deferred;
pub mod gate;
pub mod generations;
pub(crate) mod held_budget;
pub(super) mod history;
pub mod holds;
pub mod join_steps;
mod journal;
pub mod nomination;
pub(crate) mod owed;
pub mod partial;
pub(crate) mod policy_hash;
pub mod portable;
mod progress;
pub(super) mod propagation;
pub(crate) mod recheck;
pub mod remedies;
pub mod repairs;
mod reporting;
pub mod restoration;
pub mod retention;
pub(super) mod rollback;
pub mod safety;
pub mod settled;
pub mod switch_offs;
pub mod timeline;
pub mod upload;
pub use journal::{Completion, Intent, effect, entries, intent, observe, unfinished};
pub use progress::{
    Failures, Relisted, dispositions, earlier_failures, earlier_obligations, evidence,
    evidence_with_deferred, exclusions, failures, relist_evidence, save_disposition, save_evidence,
    save_round,
};
pub use reporting::{
    DeliveryHistory, Shipment, delivery_history, generation_since, observe_hub, report,
};

#[cfg(test)]
mod tests;

const VERIFICATION_RETRY_SECONDS: f64 = 30.0 * 60.0;

fn reject(reason: &str) -> StoreError {
    StoreError::Rejected(reason.into())
}

fn sql_id(value: u64) -> Result<i64> {
    i64::try_from(value).map_err(|_| reject("train identifier exceeds SQLite's integer range"))
}

fn json(value: &impl Serialize) -> Result<String> {
    serde_json::to_string(value).map_err(|e| StoreError::Invalid(format!("train record: {e}")))
}

fn decode<T: DeserializeOwned>(text: &str) -> Result<T> {
    serde_json::from_str(text).map_err(|e| StoreError::Invalid(format!("train record: {e}")))
}

fn list<T: DeserializeOwned>(
    conn: &Connection,
    sql: &str,
    args: impl rusqlite::Params,
) -> Result<Vec<T>> {
    let mut query = conn.prepare(sql)?;
    query
        .query_map(args, |row| row.get::<_, String>(0))?
        .map(|row| decode(&row?))
        .collect()
}

/// Includes the newest missed boundary even after reconciliation frees the train.
pub fn status(conn: &Connection) -> Result<Status> {
    let Some(last) = latest(conn)? else {
        return Ok(Status::default());
    };
    Ok(Status {
        active: (last.record.phase != Phase::Complete).then_some(last.record),
        pending_boundary: last.pending_boundary,
        rollback: last.rollback,
    })
}

struct Latest {
    record: Record,
    pending_boundary: Option<Timestamp>,
    rollback: Option<Rollback>,
}

/// Whether the latest train completed without shipping (retired so a later cut can verify a
/// replacement that landed on `staging`).
pub(super) fn latest_retired(conn: &Connection) -> Result<bool> {
    Ok(latest(conn)?
        .is_some_and(|last| last.record.phase == Phase::Complete && last.record.retired))
}

fn latest(conn: &Connection) -> Result<Option<Latest>> {
    let mut query = conn.prepare(
        "SELECT record_json, pending_boundary, rollback_json FROM train_records ORDER BY id DESC LIMIT 1",
    )?;
    let mut rows = query.query([])?;
    let Some(row) = rows.next()? else {
        return Ok(None);
    };
    let record: Record = decode(&row.get::<_, String>(0)?)?;
    Ok(Some(Latest {
        record,
        pending_boundary: row
            .get::<_, Option<String>>(1)?
            .map(|s| parse("pending boundary", &s))
            .transpose()?,
        rollback: row
            .get::<_, Option<String>>(2)?
            .map(|s| decode(&s))
            .transpose()?,
    }))
}

pub fn record(conn: &Connection, id: TrainId) -> Result<Option<Record>> {
    conn.query_row(
        "SELECT record_json FROM train_records WHERE id=?1",
        [sql_id(id.0)?],
        |row| row.get::<_, String>(0),
    )
    .optional()?
    .map(|s| decode(&s))
    .transpose()
}

pub fn groups(conn: &Connection, id: TrainId) -> Result<Vec<LandingGroup>> {
    list(
        conn,
        "SELECT group_json FROM train_groups WHERE train=?1 ORDER BY position",
        [sql_id(id.0)?],
    )
}

/// The caller selects eligible receipts from the integration history. Membership
/// is written exactly once. A late receipt cannot amend a cut, even on retry.
pub fn start(
    tx: &Transaction<'_>,
    expected_master: &Commit,
    cutoff: Timestamp,
    cut: &Commit,
    members: &[LandingGroup],
    now: Timestamp,
) -> Result<Record> {
    let mut receipts = HashSet::new();
    if members.is_empty()
        || cutoff > now
        || members.iter().any(|g| {
            g.accepted_at > cutoff
                || g.commits.last() != Some(&g.receipt)
                || !receipts.insert(&g.receipt)
        })
    {
        return Err(reject("invalid train cutoff or membership"));
    }
    let mut id = TrainId(1);
    if let Some(last) = latest(tx)? {
        let previous = last.record;
        // Legacy promotion may have moved master since a safe rollback.
        // The first new cut uses the canonical poll's current base.
        if previous.phase != Phase::Complete
            || previous.cutoff >= cutoff
            || (last.rollback != Some(Rollback::Safe)
                && !previous.retired
                && (previous.pin.head != *expected_master
                    || last
                        .pending_boundary
                        .is_some_and(|boundary| boundary > cutoff)))
            || (previous.retired && previous.expected_master != *expected_master)
        {
            return Err(reject("another train is active or the cut is stale"));
        }
        id = TrainId(previous.pin.train.0 + 1);
    }
    let train = Record {
        pin: Pin {
            train: id,
            generation: 1,
            head: cut.clone(),
        },
        expected_master: expected_master.clone(),
        cutoff,
        cut: cut.clone(),
        started_at: now,
        phase: Phase::Preparing,
        blocked: None,
        verification_blocks: BTreeMap::new(),
        broken_build: None,
        first_failure_at: None,
        defer_at: None,
        escalate_at: now.plus_seconds(6.0 * 3600.0),
        exclusion_conflict: None,
        owed: owed::at_cut(tx, members)?,
        retired: false,
    };
    tx.execute(
        "INSERT INTO train_records(id,record_json) VALUES(?1,?2)",
        params![sql_id(id.0)?, json(&train)?],
    )?;
    timeline::note_phase(tx, &train, now)?;
    let mut insert = tx.prepare(
        "INSERT INTO train_groups(train,position,receipt,group_json) VALUES(?1,?2,?3,?4)",
    )?;
    for (position, group) in members.iter().enumerate() {
        insert.execute(params![
            sql_id(id.0)?,
            position as i64,
            group.receipt.as_str(),
            json(group)?
        ])?;
    }
    safety::track(tx, members.iter().map(|group| &group.receipt))?;
    Ok(train)
}

fn current(conn: &Connection, pin: &Pin) -> Result<Record> {
    record(conn, pin.train)?
        .filter(|r| r.phase != Phase::Complete && r.pin == *pin)
        .ok_or_else(|| reject("the train is closed or its head or generation changed"))
}

pub(super) fn live_lease(
    tx: &Transaction<'_>,
    pin: &Pin,
    operation: &Operation,
    now: Timestamp,
) -> Result<Option<Lease>> {
    let key = json(operation)?;
    let existing = tx
        .query_row(
            "SELECT serial, writer, expires_at FROM train_leases
         WHERE train=?1 AND generation=?2 AND operation=?3",
            params![sql_id(pin.train.0)?, sql_id(pin.generation)?, key],
            |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            },
        )
        .optional()?;
    let Some((serial, holder, expiry)) = existing else {
        return Ok(None);
    };
    let expires_at = parse::<Timestamp>("lease expiry", &expiry)?;
    if expires_at <= now {
        return Ok(None);
    }
    Ok(Some(Lease {
        pin: pin.clone(),
        writer: parse("lease writer", &holder)?,
        serial: serial as u64,
        expires_at,
    }))
}

/// Different verifiers can work concurrently. Reclaiming an expired operation
/// changes its serial, even when the previous holder comes back.
pub fn claim(
    tx: &Transaction<'_>,
    pin: &Pin,
    operation: &Operation,
    writer: &MachineId,
    now: Timestamp,
    expires_at: Timestamp,
) -> Result<Lease> {
    let mut train = current(tx, pin)?;
    if expires_at <= now {
        return Err(reject("the train lease would already have expired"));
    }
    if let Operation::Verify(platform) = operation
        && !verification_due(&train, *platform, now)
    {
        return Err(reject("train verification is waiting to retry a conflict"));
    }
    if let Some(lease) = live_lease(tx, pin, operation, now)? {
        if lease.writer != *writer {
            return Err(reject("another writer holds the train lease"));
        }
        // A replacement process receives its own permission to report.
        // A running process extends its lease with Renew.
        if !matches!(
            operation,
            Operation::Verify(_) | Operation::Attribute(_) | Operation::Recheck(_)
        ) {
            return Ok(lease);
        }
    }
    if let Operation::Verify(platform) = operation
        && let Some(block) = train.verification_blocks.get_mut(platform)
    {
        // Reserve the next retry with the lease so a restarted verifier keeps the interval.
        block.retry_at = now.plus_seconds(VERIFICATION_RETRY_SECONDS);
        save(tx, &train)?;
    }
    issue(tx, pin, &json(operation)?, writer, expires_at)
}

fn issue(
    tx: &Transaction<'_>,
    pin: &Pin,
    key: &str,
    writer: &MachineId,
    expires_at: Timestamp,
) -> Result<Lease> {
    let serial: i64 = tx.query_row(
        "INSERT OR REPLACE INTO train_leases(train,generation,operation,writer,expires_at)
         VALUES(?1,?2,?3,?4,?5) RETURNING serial",
        params![
            sql_id(pin.train.0)?,
            sql_id(pin.generation)?,
            key,
            writer.as_str(),
            expires_at.to_string()
        ],
        |row| row.get(0),
    )?;
    Ok(Lease {
        pin: pin.clone(),
        writer: writer.clone(),
        serial: serial as u64,
        expires_at,
    })
}

/// Extending a live claim invalidates copies of the earlier lease. The effect
/// keeps its original identity and intent across the renewal.
pub fn renew(
    tx: &Transaction<'_>,
    lease: &Lease,
    now: Timestamp,
    expires_at: Timestamp,
) -> Result<Lease> {
    let (_, operation) = authorize(tx, lease, now)?;
    if expires_at <= lease.expires_at {
        return Err(reject("the renewal must extend the train lease"));
    }
    issue(
        tx,
        &lease.pin,
        &json(&operation)?,
        &lease.writer,
        expires_at,
    )
}

/// The route authenticates the machine. Compare every field of its claim to
/// the hub's copy, including the operation, which is absent from the wire lease.
pub fn authorize(
    tx: &Transaction<'_>,
    lease: &Lease,
    now: Timestamp,
) -> Result<(Record, Operation)> {
    let train = current(tx, &lease.pin)?;
    if lease.expires_at <= now {
        return Err(reject("the train lease expired"));
    }
    let operation = tx
        .query_row(
            "SELECT operation FROM train_leases WHERE serial=?1 AND train=?2 AND generation=?3
         AND writer=?4 AND expires_at=?5",
            params![
                sql_id(lease.serial)?,
                sql_id(lease.pin.train.0)?,
                sql_id(lease.pin.generation)?,
                lease.writer.as_str(),
                lease.expires_at.to_string()
            ],
            |row| row.get::<_, String>(0),
        )
        .optional()?
        .ok_or_else(|| reject("the train lease was replaced or revoked"))?;
    Ok((train, decode(&operation)?))
}

fn save(tx: &Connection, train: &Record) -> Result<()> {
    tx.execute(
        "UPDATE train_records SET record_json=?1 WHERE id=?2",
        params![json(train)?, sql_id(train.pin.train.0)?],
    )?;
    Ok(())
}

/// No verifier or repair writer may carry a claim across a phase transition,
/// even if the head did not move.
fn transition(
    tx: &Transaction<'_>,
    train: &mut Record,
    phase: Phase,
    now: Timestamp,
) -> Result<()> {
    if phase == Phase::Verifying {
        train.broken_build = None;
    }
    train.phase = phase;
    train.blocked = None;
    train.verification_blocks.clear();
    tx.execute(
        "DELETE FROM train_leases WHERE train=?1",
        [sql_id(train.pin.train.0)?],
    )?;
    save(tx, train)?;
    timeline::note_phase(tx, train, now)
}

/// Only the hub decides when evidence allows promotion or a repair is needed.
/// Git observations drive the other transitions.
pub fn set_phase(tx: &Transaction<'_>, lease: &Lease, phase: Phase, now: Timestamp) -> Result<()> {
    let (mut train, _) = authorize(tx, lease, now)?;
    apply_phase(tx, &mut train, phase, now)
}

/// Moves a train whose verifiers have already finished once a concurrent
/// staging replay or push clears.
pub(super) fn advance_phase(
    tx: &Transaction<'_>,
    pin: &Pin,
    phase: Phase,
    now: Timestamp,
) -> Result<()> {
    let mut train = current(tx, pin)?;
    apply_phase(tx, &mut train, phase, now)
}

fn apply_phase(
    tx: &Transaction<'_>,
    train: &mut Record,
    phase: Phase,
    now: Timestamp,
) -> Result<()> {
    if !matches!(
        (train.phase, phase),
        (Phase::Verifying, Phase::Repairing | Phase::Promoting)
            | (Phase::Repairing, Phase::Verifying)
    ) || unfinished(tx, train.pin.train)?.is_some()
    {
        return Err(reject("the train cannot change phase now"));
    }
    if phase == Phase::Promoting && propagation::next(tx, train)?.is_some() {
        return Err(reject(
            "a staging repair still needs a verdict or an adaptation owner",
        ));
    }
    transition(tx, train, phase, now)
}

pub fn set_blocked(
    tx: &Transaction<'_>,
    lease: &Lease,
    reason: Option<String>,
    now: Timestamp,
) -> Result<()> {
    let (mut train, operation) = authorize(tx, lease, now)?;
    if let Operation::Verify(platform) = operation {
        let Some(reason) = reason else {
            return clear_verification_block(tx, &train.pin, platform);
        };
        let shows_verification_reason = train.blocked.as_deref() == verification_reason(&train);
        train.verification_blocks.insert(
            platform,
            VerificationBlock {
                reason,
                retry_at: now.plus_seconds(VERIFICATION_RETRY_SECONDS),
            },
        );
        if shows_verification_reason {
            train.blocked = verification_reason(&train).map(str::to_owned);
        }
    } else {
        train.blocked = reason;
    }
    save(tx, &train)
}

/// A successful listing or an operator relist lets this platform verify immediately.
pub fn clear_verification_block(tx: &Transaction<'_>, pin: &Pin, platform: Os) -> Result<()> {
    let mut train = current(tx, pin)?;
    let shows_verification_reason = train.blocked.as_deref() == verification_reason(&train);
    if train.verification_blocks.remove(&platform).is_some() {
        if shows_verification_reason {
            train.blocked = verification_reason(&train).map(str::to_owned);
        }
        save(tx, &train)?;
    }
    Ok(())
}

fn verification_reason(train: &Record) -> Option<&str> {
    train
        .verification_blocks
        .values()
        .next()
        .map(|block| block.reason.as_str())
}

pub(super) fn verification_due(train: &Record, platform: Os, now: Timestamp) -> bool {
    train
        .verification_blocks
        .get(&platform)
        .is_none_or(|block| now >= block.retry_at)
}

/// Later findings and repairs keep the original repair window.
pub fn note_failure(
    tx: &Transaction<'_>,
    lease: &Lease,
    defer_after_minutes: u32,
    now: Timestamp,
) -> Result<()> {
    let (mut train, _) = authorize(tx, lease, now)?;
    start_repair_window(tx, &mut train, defer_after_minutes, now)
}

fn start_repair_window(
    tx: &Transaction<'_>,
    train: &mut Record,
    defer_after_minutes: u32,
    now: Timestamp,
) -> Result<()> {
    if train.first_failure_at.is_none() {
        train.first_failure_at = Some(now);
        train.defer_at = Some(now.plus_seconds(f64::from(defer_after_minutes) * 60.0));
        save(tx, train)?;
    }
    Ok(())
}

pub fn pending_boundary(
    tx: &Transaction<'_>,
    lease: &Lease,
    boundary: Timestamp,
    now: Timestamp,
) -> Result<()> {
    let (train, _) = authorize(tx, lease, now)?;
    remember_boundary(tx, &train.pin, boundary, now)
}

/// A canonical poll updates scheduling metadata in the transaction that read
/// the pin. It does not own or renew any verifier's operation lease.
pub(super) fn remember_boundary(
    tx: &Transaction<'_>,
    pin: &Pin,
    boundary: Timestamp,
    now: Timestamp,
) -> Result<()> {
    let train = current(tx, pin)?;
    if boundary > train.cutoff && boundary <= now {
        tx.execute(
            "UPDATE train_records SET pending_boundary=?1 WHERE id=?2
             AND (pending_boundary IS NULL OR pending_boundary<?1)",
            params![boundary.to_string(), sql_id(train.pin.train.0)?],
        )?;
    }
    Ok(())
}

pub fn set_rollback(
    tx: &Transaction<'_>,
    lease: &Lease,
    rollback: Option<&Rollback>,
    now: Timestamp,
) -> Result<()> {
    authorize(tx, lease, now)?;
    tx.execute(
        "UPDATE train_records SET rollback_json=?1 WHERE id=?2",
        params![rollback.map(json).transpose()?, sql_id(lease.pin.train.0)?],
    )?;
    Ok(())
}

/// Publication runs under the same write lock as a claim. Retire outstanding
/// writers immediately, even when disabling a train with a push in flight.
/// `cause` says what changed, for the journal of the generation an enabled policy starts.
pub(super) fn change_policy(
    tx: &Transaction<'_>,
    pin: &Pin,
    disable: bool,
    cause: &str,
    now: Timestamp,
) -> Result<()> {
    let mut record = current(tx, pin)?;
    let rollback = if disable {
        clear_verification_blocks(&mut record);
        save(tx, &record)?;
        tx.execute(
            "DELETE FROM train_leases WHERE train=?1",
            [sql_id(pin.train.0)?],
        )?;
        Some(
            if unfinished(tx, pin.train)?.is_some() || record.phase == Phase::Reconciling {
                Rollback::Draining
            } else {
                Rollback::Blocked(
                    "Have a canonical verifier poll staging to confirm the cut and any repairs before legacy promotion resumes."
                        .into(),
                )
            },
        )
    } else {
        invalidate(tx, pin, cause, now)?;
        None
    };
    tx.execute(
        "UPDATE train_records SET rollback_json=?1 WHERE id=?2",
        params![
            rollback.as_ref().map(json).transpose()?,
            sql_id(pin.train.0)?
        ],
    )?;
    Ok(())
}

/// Called in the publication or landing transaction when the required checks
/// change. A writer that already received permission to push must report first. A verifying or
/// promoting train starts a new generation, journaled with `cause`.
pub(super) fn invalidate(tx: &Connection, pin: &Pin, cause: &str, now: Timestamp) -> Result<()> {
    let mut record = current(tx, pin)?;
    if unfinished(tx, pin.train)?.is_some() {
        return Err(reject(
            "observe the outstanding push before changing train obligations",
        ));
    }
    if record.phase == Phase::Promoting {
        // No promotion has started. Discard replacement verdicts together
        // with the superseded obligations and recheck the original failures.
        tx.execute("DELETE FROM train_dispositions WHERE train=?1 AND json_extract(disposition_json,'$.verified_replacement') IS NOT NULL", [sql_id(pin.train.0)?])?;
    }
    if matches!(record.phase, Phase::Verifying | Phase::Promoting) {
        generations::advance(tx, &mut record, cause, now)?;
        record.phase = Phase::Verifying;
        clear_verification_blocks(&mut record);
        save(tx, &record)?;
        timeline::note_phase(tx, &record, now)?;
    }
    tx.execute(
        "DELETE FROM train_leases WHERE train=?1",
        [sql_id(pin.train.0)?],
    )?;
    Ok(())
}

fn clear_verification_blocks(record: &mut Record) {
    if record.blocked.as_deref() == verification_reason(record) {
        record.blocked = None;
    }
    record.verification_blocks.clear();
}

pub(super) fn release(tx: &Transaction<'_>, lease: &Lease, now: Timestamp) -> Result<()> {
    authorize(tx, lease, now)?;
    tx.execute(
        "DELETE FROM train_leases WHERE serial=?1",
        [sql_id(lease.serial)?],
    )?;
    Ok(())
}
