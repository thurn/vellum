//! Checks switched off at the end of a train's repair window, and the new generation that lets
//! the train verify again without them.
//!
//! When the repair window (`[train] defer_after_minutes`) ends, upkeep switches off a failing
//! check that no landing could be attributed to if its record has no product catch, the same
//! rule a candidate applies. The switch alone does not move the train: the failure stays in the
//! generation's evidence, and a relisting can never remove a failed check. So once every failure
//! at the head is switched off, the train starts a new generation on the same head. Its
//! verifiers list the head again without the switched-off checks, and passes already stored for
//! the same inputs come back from the results cache.

use ignite_core::ids::{CheckName, MachineId, TicketId};
use ignite_core::protocol::hub::ResultKey;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{Phase, Pin, Remedy, RemedyEntry, TrainId};
use rusqlite::{Connection, Transaction, params};
use serde::{Deserialize, Serialize};

use super::{current, journal, json, list, reject, sql_id, transition};
use crate::Result;

/// One check upkeep switched off for a train: the failing result, the pin whose evidence held
/// it, the repair ticket that owned it and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SwitchOff {
    pub check: CheckName,
    pub result: ResultKey,
    pub pin: Pin,
    pub ticket: TicketId,
    pub reason: String,
    pub at: Timestamp,
}

/// Add `entry` to its train's journal.
pub fn record(tx: &Transaction<'_>, entry: &SwitchOff) -> Result<()> {
    tx.execute(
        "INSERT INTO train_switch_offs(train,generation,entry_json) VALUES(?1,?2,?3)",
        params![
            sql_id(entry.pin.train.0)?,
            sql_id(entry.pin.generation)?,
            json(entry)?
        ],
    )?;
    Ok(())
}

/// The checks switched off for `train`, oldest first.
pub fn entries(conn: &Connection, train: TrainId) -> Result<Vec<SwitchOff>> {
    list(
        conn,
        "SELECT entry_json FROM train_switch_offs WHERE train=?1 ORDER BY seq",
        [sql_id(train.0)?],
    )
}

/// The distinct checks switched off for `train`. They stay out of the train's obligations even
/// after a landing on `staging` switches one back on, since the train does not carry that landing.
pub fn checks(conn: &Connection, train: TrainId) -> Result<Vec<CheckName>> {
    let mut names: Vec<CheckName> = entries(conn, train)?
        .into_iter()
        .map(|entry| entry.check)
        .collect();
    names.sort();
    names.dedup();
    Ok(names)
}

/// Start the next generation on the train's head after its last failures were switched off, and
/// journal it as a recut by `machine`. The head, the cut and the repair window stay.
///
/// Applies only while the train is verifying or repairing with no Git effect waiting for an
/// observation, so it can never strand a push.
pub fn recut(
    tx: &Transaction<'_>,
    pin: &Pin,
    machine: &MachineId,
    reason: &str,
    now: Timestamp,
) -> Result<Pin> {
    let mut train = current(tx, pin)?;
    if !matches!(train.phase, Phase::Verifying | Phase::Repairing) {
        return Err(reject(
            "only a verifying or repairing train can verify again without a check",
        ));
    }
    if journal::unfinished(tx, train.pin.train)?.is_some() {
        return Err(reject("another train operation needs a remote observation"));
    }
    train.pin.generation += 1;
    transition(tx, &mut train, Phase::Verifying, now)?;
    journal::remedy(
        tx,
        &RemedyEntry {
            remedy: Remedy::Recut,
            pin: pin.clone(),
            machine: machine.clone(),
            reason: reason.to_owned(),
            at: now,
        },
    )?;
    Ok(train.pin)
}
