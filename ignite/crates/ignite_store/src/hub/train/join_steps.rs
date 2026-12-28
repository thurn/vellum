//! When each step of a train's join with `staging` began (see [`JoinStep`]). `ignite train show`
//! and the train's page print the steps with how long each took.

use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{
    JoinStep, JoinStepEntry, Lease, Operation, Phase, Pin, Record,
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};

use super::{decode, json, reject, sql_id};
use crate::Result;
use crate::hub::results::parse;

/// Records that the verifier holding `lease` began `step` of the join.
pub(crate) fn begin(
    tx: &Transaction<'_>,
    lease: &Lease,
    step: JoinStep,
    now: Timestamp,
) -> Result<()> {
    let (record, operation) = super::authorize(tx, lease, now)?;
    if operation != Operation::Reconcile || record.phase != Phase::Reconciling {
        return Err(reject("only a reconciliation has join steps"));
    }
    insert(tx, &record.pin, step, now)
}

/// Records that the hub does not offer the join of `record`'s train. It decides that again at
/// each poll, so only the first of a run of them is kept.
pub(super) fn held(tx: &Transaction<'_>, record: &Record, now: Timestamp) -> Result<()> {
    let last: Option<String> = tx
        .query_row(
            "SELECT step FROM train_join_steps WHERE train=?1 ORDER BY seq DESC LIMIT 1",
            [sql_id(record.pin.train.0)?],
            |row| row.get(0),
        )
        .optional()?;
    if last == Some(json(&JoinStep::Adaptation)?) {
        return Ok(());
    }
    insert(tx, &record.pin, JoinStep::Adaptation, now)
}

fn insert(tx: &Transaction<'_>, pin: &Pin, step: JoinStep, now: Timestamp) -> Result<()> {
    tx.execute(
        "INSERT INTO train_join_steps(train,generation,step,at) VALUES(?1,?2,?3,?4)",
        params![
            sql_id(pin.train.0)?,
            sql_id(pin.generation)?,
            json(&step)?,
            now.to_string()
        ],
    )?;
    Ok(())
}

/// The steps of the join of `record`'s train, oldest first.
pub fn entries(conn: &Connection, record: &Record) -> Result<Vec<JoinStepEntry>> {
    let train = sql_id(record.pin.train.0)?;
    let completed: Option<String> = conn.query_row(
        "SELECT MAX(at) FROM train_phases WHERE train=?1 AND phase='complete'",
        [train],
        |row| row.get(0),
    )?;
    let mut next = completed.map(|at| parse("train phase", &at)).transpose()?;
    let rows = conn
        .prepare("SELECT step, at FROM train_join_steps WHERE train=?1 ORDER BY seq DESC")?
        .query_map([train], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut entries = Vec::new();
    for (step, at) in rows {
        let at = parse("train join step", &at)?;
        entries.push(JoinStepEntry {
            step: decode(&step)?,
            at,
            ended_at: next.replace(at),
        });
    }
    entries.reverse();
    Ok(entries)
}
