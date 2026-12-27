//! The hub's queue of a train generation's portable batches (see
//! [`ignite_core::tipround::shared::train::portable`]).
//!
//! The owner of a portable family publishes its batches in run order. Any canonical host or
//! `[train] helpers` machine may then lease one batch at a time. A lease lasts
//! [`LEASE_SECONDS`] and is renewed while its batch runs. One that lapses, or that a new
//! generation revokes, returns its batch to the queue, so nothing waits on a machine that has
//! gone offline. The owner's own claims of its family's batches (`Action::Batch`) use the same
//! rows: a batch a helper holds is refused to the owner, and a batch the owner holds is never
//! handed to a helper.

use std::collections::BTreeSet;

use ignite_core::ids::MachineId;
use ignite_core::protocol::hub::{TipClaim, TipClaimReply};
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::Policy;
use ignite_core::tipround::shared::train::portable::{Batch, Grant, LEASE_SECONDS, Reply};
use ignite_core::tipround::shared::train::{Action, Operation, Phase, Pin, Record, Response};
use rusqlite::{Connection, OptionalExtension, Transaction, params};

use super::{decode, json, reject, sql_id};
use crate::Result;
use crate::hub::results::parse;

/// Whether `action` is one of the portable requests a helper may send without a train lease.
pub(crate) fn is_helper_action(action: &Action) -> bool {
    matches!(
        action,
        Action::PortableTake { .. } | Action::PortableRenew { .. } | Action::PortableDone { .. }
    )
}

/// Refuses a portable request from a machine outside the roster: the canonical hosts and
/// `[train] helpers`. A policy without helpers shares no batch with anyone.
pub(crate) fn require_roster(
    conn: &Connection,
    machine: &MachineId,
    policy: &Policy,
) -> Result<()> {
    let helpers = policy.train.as_ref().map(|t| &t.helpers);
    let name = crate::hub::fleet::name_and_os_of(conn, machine.as_str())?.map(|(name, _)| name);
    let listed = |name: &str| {
        helpers.is_some_and(|h| h.iter().any(|h| h.eq_ignore_ascii_case(name)))
            || policy
                .candidate
                .canonical_hosts
                .values()
                .any(|h| h.eq_ignore_ascii_case(name))
    };
    if helpers.is_none_or(Vec::is_empty) || !name.as_deref().is_some_and(listed) {
        return Err(reject(&format!(
            "{machine} is not a canonical host or train helper"
        )));
    }
    Ok(())
}

/// Runs one portable action against the active generation `record`.
pub(crate) fn execute(
    tx: &Transaction<'_>,
    record: &Record,
    machine: &MachineId,
    platform: Option<ignite_core::config::Os>,
    action: &Action,
    now: Timestamp,
    response: &mut Response,
) -> Result<()> {
    if record.phase != Phase::Verifying {
        return Err(reject("the train is not verifying"));
    }
    let pin = &record.pin;
    let granted = match action {
        Action::PortableQueue { lease, batches } => {
            let (_, operation) = super::authorize(tx, lease, now)?;
            if platform.is_none_or(|os| operation != Operation::Verify(os)) {
                return Err(reject("only a current verifier can queue portable batches"));
            }
            queue(tx, pin, batches, now)?;
            None
        }
        Action::PortableTake { families } => take(tx, pin, machine, families, now)?,
        Action::PortableRenew {
            pin: asked,
            family,
            batch,
        } => {
            require_pin(pin, asked)?;
            Some(renew(tx, pin, machine, family, *batch, now)?)
        }
        Action::PortableDone {
            pin: asked,
            family,
            batch,
        } => {
            require_pin(pin, asked)?;
            done(tx, pin, machine, family, *batch, now)?;
            None
        }
        _ => return Err(reject("not a portable train request")),
    };
    response.portable = Some(Reply {
        granted,
        open: open(tx, pin)?,
    });
    Ok(())
}

/// A request made under an earlier generation has lost its lease: a repair or recut revoked it.
fn require_pin(current: &Pin, asked: &Pin) -> Result<()> {
    if current != asked {
        return Err(reject(
            "the portable lease was revoked by a new train generation",
        ));
    }
    Ok(())
}

/// A slice may admit a different subset of the same numbered batch. Refresh the checks
/// and their rank when the owner publishes that batch again. A helper with a live lease
/// must still resume the checks it took, even if the next slice has started.
fn queue(tx: &Transaction<'_>, pin: &Pin, batches: &[Batch], now: Timestamp) -> Result<()> {
    if batches
        .iter()
        .any(|batch| batch.checks.iter().any(|key| key.platform.is_some()))
    {
        return Err(reject("a portable batch names a platform's check"));
    }
    let (train, generation) = (sql_id(pin.train.0)?, sql_id(pin.generation)?);
    tx.execute(
        "DELETE FROM train_portable_batches WHERE train != ?1 OR generation != ?2",
        params![train, generation],
    )?;
    let mut insert = tx.prepare_cached(
        "INSERT INTO train_portable_batches
         (train, generation, family, batch, rank, checks_json) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT (train, generation, family, batch) DO UPDATE SET
           rank = excluded.rank, checks_json = excluded.checks_json,
           machine = NULL, expires_at = NULL, done_at = NULL
         WHERE machine IS NULL OR expires_at <= ?7",
    )?;
    let now = now.to_string();
    for batch in batches {
        insert.execute(params![
            train,
            generation,
            batch.family,
            batch.batch,
            batch.rank,
            json(&batch.checks)?,
            now
        ])?;
    }
    Ok(())
}

/// One row's lease state.
struct Held {
    family: String,
    batch: u32,
    machine: Option<String>,
    expires_at: Option<Timestamp>,
}

impl Held {
    fn live(&self, now: Timestamp) -> bool {
        self.machine.is_some() && self.expires_at.is_some_and(|at| at > now)
    }

    fn holder_is(&self, machine: &MachineId) -> bool {
        self.machine.as_deref() == Some(machine.as_str())
    }
}

/// The generation's batches that no machine has finished, in run order.
fn open_rows(tx: &Connection, pin: &Pin) -> Result<Vec<Held>> {
    let mut rows = tx.prepare_cached(
        "SELECT family, batch, machine, expires_at FROM train_portable_batches
         WHERE train = ?1 AND generation = ?2 AND done_at IS NULL ORDER BY rank, family, batch",
    )?;
    let read = rows.query_map(
        params![sql_id(pin.train.0)?, sql_id(pin.generation)?],
        |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, u32>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, Option<String>>(3)?,
            ))
        },
    )?;
    let mut held = Vec::new();
    for row in read {
        let (family, batch, machine, expires_at) = row?;
        held.push(Held {
            family,
            batch,
            machine,
            expires_at: expires_at.map(|at| parse("time", &at)).transpose()?,
        });
    }
    Ok(held)
}

fn lease(
    tx: &Connection,
    pin: &Pin,
    machine: &MachineId,
    family: &str,
    batch: u32,
    now: Timestamp,
) -> Result<Grant> {
    let expires_at = now.plus_seconds(LEASE_SECONDS);
    let (train, generation) = (sql_id(pin.train.0)?, sql_id(pin.generation)?);
    tx.execute(
        "UPDATE train_portable_batches SET machine = ?5, expires_at = ?6, done_at = NULL
         WHERE train = ?1 AND generation = ?2 AND family = ?3 AND batch = ?4",
        params![
            train,
            generation,
            family,
            batch,
            machine.as_str(),
            expires_at.to_string()
        ],
    )?;
    let (rank, checks): (u32, String) = tx.query_row(
        "SELECT rank, checks_json FROM train_portable_batches
         WHERE train = ?1 AND generation = ?2 AND family = ?3 AND batch = ?4",
        params![train, generation, family, batch],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    Ok(Grant {
        pin: pin.clone(),
        batch: Batch {
            family: family.to_owned(),
            batch,
            rank,
            checks: decode(&checks)?,
        },
        expires_at,
    })
}

/// The batch `machine` already holds, so a helper that restarted mid-batch resumes it, or else
/// the first open batch in run order whose lease is free or has lapsed, of one of `families`
/// unless that is empty.
fn take(
    tx: &Connection,
    pin: &Pin,
    machine: &MachineId,
    families: &[String],
    now: Timestamp,
) -> Result<Option<Grant>> {
    let families: BTreeSet<&str> = families.iter().map(String::as_str).collect();
    let open = open_rows(tx, pin)?;
    let next = open
        .iter()
        .find(|row| row.holder_is(machine) && row.live(now))
        .or_else(|| {
            open.iter().find(|row| {
                (families.is_empty() || families.contains(row.family.as_str())) && !row.live(now)
            })
        });
    next.map(|row| lease(tx, pin, machine, &row.family, row.batch, now))
        .transpose()
}

/// Extends `machine`'s lease on the batch. A lapsed lease that no other machine has taken is
/// still the holder's. One another machine took, or a batch already done, is lost.
fn renew(
    tx: &Connection,
    pin: &Pin,
    machine: &MachineId,
    family: &str,
    batch: u32,
    now: Timestamp,
) -> Result<Grant> {
    let held = row(tx, pin, family, batch)?;
    if !held
        .as_ref()
        .is_some_and(|(held, done)| held.holder_is(machine) && !done)
    {
        return Err(reject(&format!(
            "the portable lease on batch {batch} of {family} was lost"
        )));
    }
    lease(tx, pin, machine, family, batch, now)
}

/// Marks the batch done and frees its lease, unless another machine has taken it since, in
/// which case that machine's lease stands.
fn done(
    tx: &Connection,
    pin: &Pin,
    machine: &MachineId,
    family: &str,
    batch: u32,
    now: Timestamp,
) -> Result<()> {
    if row(tx, pin, family, batch)?.is_some_and(|(held, _)| held.holder_is(machine)) {
        finish(tx, pin, family, batch, now)?;
    }
    Ok(())
}

fn finish(tx: &Connection, pin: &Pin, family: &str, batch: u32, now: Timestamp) -> Result<()> {
    tx.execute(
        "UPDATE train_portable_batches SET machine = NULL, expires_at = NULL, done_at = ?5
         WHERE train = ?1 AND generation = ?2 AND family = ?3 AND batch = ?4",
        params![
            sql_id(pin.train.0)?,
            sql_id(pin.generation)?,
            family,
            batch,
            now.to_string()
        ],
    )?;
    Ok(())
}

fn row(tx: &Connection, pin: &Pin, family: &str, batch: u32) -> Result<Option<(Held, bool)>> {
    let found: Option<(Option<String>, Option<String>, bool)> = tx
        .query_row(
            "SELECT machine, expires_at, done_at IS NOT NULL FROM train_portable_batches
             WHERE train = ?1 AND generation = ?2 AND family = ?3 AND batch = ?4",
            params![sql_id(pin.train.0)?, sql_id(pin.generation)?, family, batch],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    found
        .map(|(machine, expires_at, done)| {
            Ok((
                Held {
                    family: family.to_owned(),
                    batch,
                    machine,
                    expires_at: expires_at.map(|at| parse("time", &at)).transpose()?,
                },
                done,
            ))
        })
        .transpose()
}

/// The owner's claim of a queued batch (`Action::Batch`), or `None` when the batch is not in
/// the queue and the claim goes to the ordinary tip claims. A batch another machine holds or
/// has finished since the owner's round queued it is refused: its results are stored, and the
/// owner's next round finds them. A claim of the next batch of a family means the owner has
/// finished its earlier ones, except the other batch of a pair being built together.
pub(crate) fn claim(
    tx: &Connection,
    pin: &Pin,
    claim: &TipClaim,
    other: Option<u32>,
    now: Timestamp,
) -> Result<Option<TipClaimReply>> {
    let Some((held, done)) = row(tx, pin, &claim.family, claim.batch)? else {
        return Ok(None);
    };
    if done || (held.live(now) && !held.holder_is(&claim.machine)) {
        return Ok(Some(TipClaimReply {
            granted: false,
            expires_at: held.expires_at,
            builder: None,
        }));
    }
    for earlier in open_rows(tx, pin)?.into_iter().filter(|row| {
        row.holder_is(&claim.machine)
            && row.family == claim.family
            && row.batch != claim.batch
            && Some(row.batch) != other
    }) {
        finish(tx, pin, &earlier.family, earlier.batch, now)?;
    }
    let grant = lease(tx, pin, &claim.machine, &claim.family, claim.batch, now)?;
    Ok(Some(TipClaimReply {
        granted: true,
        expires_at: Some(grant.expires_at),
        builder: None,
    }))
}

fn open(tx: &Connection, pin: &Pin) -> Result<u32> {
    Ok(tx.query_row(
        "SELECT count(*) FROM train_portable_batches
         WHERE train = ?1 AND generation = ?2 AND done_at IS NULL",
        params![sql_id(pin.train.0)?, sql_id(pin.generation)?],
        |row| row.get(0),
    )?)
}
