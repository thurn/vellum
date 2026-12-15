//! Ownership of a release failure outlives a verifier attempt and a ticket claim.

use std::collections::BTreeMap;

use ignite_core::config::Os;
use ignite_core::ids::{Commit, TicketId};
use ignite_core::protocol::hub::{RegressionReport, ResultKey, TrainRepairTarget};
use ignite_core::tipround::shared::train::{LandingGroup, Phase, Pin, Record, TrainId};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};

use super::{decode, json, sql_id};
use crate::Result;

pub const LABEL: &str = "train-repair";
pub const INFRASTRUCTURE_LABEL: &str = "train-infrastructure";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cause {
    Landing(Commit),
    Unattributed,
    Infrastructure(Os),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sighting {
    pub pin: Pin,
    pub platform: Os,
    pub result: Option<ResultKey>,
    pub attribution: Option<RegressionReport>,
    pub infrastructure: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Repair {
    pub cause: Cause,
    pub landing: Option<LandingGroup>,
    pub original_authors: BTreeMap<TicketId, String>,
    pub evidence: Vec<Sighting>,
}

pub fn owners(conn: &Connection, train: TrainId) -> Result<Vec<(TicketId, Repair)>> {
    let mut query = conn.prepare_cached(
        "SELECT ticket, repair_json FROM train_repairs WHERE train=?1 ORDER BY ticket",
    )?;
    query
        .query_map([sql_id(train.0)?], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?
        .map(|row| {
            let (ticket, repair) = row?;
            Ok((super::parse("repair ticket", &ticket)?, decode(&repair)?))
        })
        .collect()
}

pub fn save(
    tx: &Transaction<'_>,
    train: TrainId,
    ticket: &TicketId,
    repair: &Repair,
) -> Result<()> {
    tx.execute(
        "INSERT INTO train_repairs(train,cause,ticket,repair_json) VALUES (?1,?2,?3,?4)
         ON CONFLICT(ticket) DO UPDATE SET cause=excluded.cause,repair_json=excluded.repair_json",
        params![
            sql_id(train.0)?,
            json(&repair.cause)?,
            ticket.as_str(),
            json(repair)?
        ],
    )?;
    Ok(())
}

pub fn sealed(conn: &Connection) -> Result<Vec<TicketId>> {
    let mut query = conn.prepare_cached(
        "SELECT r.ticket FROM train_repairs r
         JOIN train_records tr ON tr.id=r.train
         JOIN tickets t ON t.id=r.ticket
         WHERE t.status<>'closed'
           AND json_extract(tr.record_json,'$.phase') IN ('promoting','reconciling','complete')",
    )?;
    query
        .query_map([], |row| row.get::<_, String>(0))?
        .map(|row| super::parse("repair ticket", &row?))
        .collect()
}

fn owned(conn: &Connection, ticket: &TicketId) -> Result<Option<(Record, Repair)>> {
    conn.query_row(
        "SELECT t.record_json,r.repair_json FROM train_repairs r JOIN train_records t ON t.id=r.train
         WHERE r.ticket=?1",
        [ticket.as_str()],
        |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
    )
    .optional()?
    .map(|(train, repair)| Ok((decode(&train)?, decode(&repair)?)))
    .transpose()
}

/// Distinguish ordinary tickets from train repairs whose train has sealed.
pub enum Target {
    Ordinary,
    Inactive,
    Active(TrainRepairTarget),
}

pub fn target(conn: &Connection, ticket: &TicketId) -> Result<Target> {
    let Some((train, repair)) = owned(conn, ticket)? else {
        return Ok(Target::Ordinary);
    };
    if repair.evidence.is_empty() || !matches!(train.phase, Phase::Verifying | Phase::Repairing) {
        return Ok(Target::Inactive);
    }
    let source = match repair.cause {
        Cause::Landing(commit) => super::evidence(conn, &train.pin)?
            .iter()
            .any(|snapshot| {
                repair.evidence.iter().any(|seen| {
                    seen.attribution
                        .as_ref()
                        .is_some_and(|report| report.caused_by.is_some())
                        && seen
                            .result
                            .as_ref()
                            .is_some_and(|key| snapshot.failed.contains(key))
                })
            })
            .then_some(commit),
        Cause::Unattributed => None,
        Cause::Infrastructure(_) => return Ok(Target::Ordinary),
    };
    let defer_at = train
        .defer_at
        .ok_or_else(|| super::reject("the train repair has no deadline"))?;
    Ok(Target::Active(TrainRepairTarget {
        pin: train.pin,
        source,
        defer_at,
    }))
}
