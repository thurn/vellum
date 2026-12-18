//! The train's generations and why each began. Every new generation after the cut goes through
//! [`advance`], which writes its cause into the journal in the same transaction, so `ignite
//! train show` and the train page can say why a train verified the same head again. Release
//! train 7 began generation 2 on an unchanged head after 1 hour 27 minutes of verification,
//! and its journal recorded no recut, relist or repair that explained it.

use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{GenerationEntry, Pin, Record, TrainId};
use rusqlite::{Connection, params};

use super::{reject, sql_id};
use crate::Result;

/// Starts `record`'s next generation and journals `cause`. The caller saves the record.
pub(super) fn advance(
    conn: &Connection,
    record: &mut Record,
    cause: &str,
    now: Timestamp,
) -> Result<()> {
    let cause = cause.trim();
    if cause.is_empty() {
        return Err(reject("a new train generation needs a cause"));
    }
    record.pin.generation += 1;
    conn.execute(
        "INSERT INTO train_generations(train,generation,at,cause) VALUES(?1,?2,?3,?4)",
        params![
            sql_id(record.pin.train.0)?,
            sql_id(record.pin.generation)?,
            now.to_string(),
            cause
        ],
    )?;
    Ok(())
}

/// The generations `train` started after its cut, oldest first. The pins carry the head the
/// train has now, because a row records only the generation.
pub fn entries(conn: &Connection, train: &Pin) -> Result<Vec<GenerationEntry>> {
    let mut select = conn.prepare(
        "SELECT generation, at, cause FROM train_generations WHERE train=?1 ORDER BY generation",
    )?;
    let rows = select.query_map([sql_id(train.train.0)?], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
        ))
    })?;
    let mut entries = Vec::new();
    for row in rows {
        let (generation, at, cause) = row?;
        entries.push(GenerationEntry {
            pin: Pin {
                train: TrainId(train.train.0),
                generation: u64::try_from(generation)
                    .map_err(|_| reject("a train generation is negative"))?,
                head: train.head.clone(),
            },
            cause,
            at: at
                .parse()
                .map_err(|_| reject("a train generation has an invalid time"))?,
        });
    }
    Ok(entries)
}
