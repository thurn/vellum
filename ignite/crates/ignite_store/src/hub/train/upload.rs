//! The parts of a verifier's train evidence, held until the hub has all of them (see
//! `ignite_core::tipround::shared::train::upload`).

use ignite_core::ids::InputHash;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::upload::{Part, Upload};
use ignite_core::tipround::shared::train::{Lease, Operation, Phase};
use rusqlite::{Transaction, params};

use super::{authorize, reject, sql_id};
use crate::Result;

/// What the hub did with one part.
#[derive(Debug, PartialEq, Eq)]
pub enum Received {
    /// The upload still lacks a part. These are the indices the hub holds.
    Held(Vec<u32>),
    /// Every part has arrived. Its rows are gone, and the caller handles the evidence in the
    /// same transaction, so a refusal of the evidence keeps the parts for a retry.
    Joined(Box<Upload>),
}

/// Stores `part` under the lease of the platform's verifier. Parts of any other upload from the
/// platform are dropped: the verifier sends one upload at a time, so they were abandoned.
pub fn receive(
    tx: &Transaction<'_>,
    lease: &Lease,
    part: &Part,
    now: Timestamp,
) -> Result<Received> {
    let (record, operation) = authorize(tx, lease, now)?;
    let Operation::Verify(platform) = operation else {
        return Err(reject("evidence needs a verification lease"));
    };
    if record.phase != Phase::Verifying {
        return Err(reject("the train is not verifying"));
    }
    if part.count == 0 || part.index >= part.count {
        return Err(reject("the evidence part's index is outside its upload"));
    }
    let (train, generation) = (sql_id(lease.pin.train.0)?, sql_id(lease.pin.generation)?);
    let platform = platform.as_str();
    tx.execute(
        "DELETE FROM train_evidence_parts WHERE platform=?3
         AND NOT (train=?1 AND generation=?2 AND upload=?4 AND count=?5)",
        params![
            train,
            generation,
            platform,
            part.upload.as_str(),
            part.count
        ],
    )?;
    tx.execute(
        "INSERT INTO train_evidence_parts(train,generation,platform,upload,part,count,text)
         VALUES(?1,?2,?3,?4,?5,?6,?7)
         ON CONFLICT(train,generation,platform,upload,part) DO UPDATE SET text=excluded.text",
        params![
            train,
            generation,
            platform,
            part.upload.as_str(),
            part.index,
            part.count,
            part.text
        ],
    )?;
    let held: Vec<(u32, String)> = tx
        .prepare(
            "SELECT part,text FROM train_evidence_parts
             WHERE train=?1 AND generation=?2 AND platform=?3 AND upload=?4 ORDER BY part",
        )?
        .query_map(
            params![train, generation, platform, part.upload.as_str()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?
        .collect::<rusqlite::Result<_>>()?;
    if held.len() < part.count as usize {
        return Ok(Received::Held(held.into_iter().map(|(i, _)| i).collect()));
    }
    let parts: Vec<Part> = held
        .into_iter()
        .map(|(index, text)| Part {
            upload: part.upload.clone(),
            index,
            count: part.count,
            text,
        })
        .collect();
    let upload = Upload::join(&parts).map_err(|why| reject(&why))?;
    forget(tx, lease, &part.upload)?;
    Ok(Received::Joined(Box::new(upload)))
}

fn forget(tx: &Transaction<'_>, lease: &Lease, upload: &InputHash) -> Result<()> {
    tx.execute(
        "DELETE FROM train_evidence_parts WHERE train=?1 AND generation=?2 AND upload=?3",
        params![
            sql_id(lease.pin.train.0)?,
            sql_id(lease.pin.generation)?,
            upload.as_str()
        ],
    )?;
    Ok(())
}
