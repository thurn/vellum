//! Recent local work used to estimate a new ticket.
use super::{Arc, BTreeSet, Connection, LandedWork, Result, Timestamp, Worked, areas};
/// The repository paths that every landed ticket touched, without repeats, standing in for the
/// list of tracked files that the hub cannot read. They are read again only after a ticket or an
/// edge changed.
pub(crate) fn landed_files(conn: &Connection) -> Result<Arc<Vec<String>>> {
    ignite_store::hub::shared_reads::kept(conn, "landed files", read_landed_files)
}

fn read_landed_files(conn: &Connection) -> Result<Vec<String>> {
    let mut statement = conn.prepare("SELECT landed FROM tickets WHERE landed IS NOT NULL")?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
    let mut files = BTreeSet::new();
    for row in rows {
        if let Ok(work) = serde_json::from_str::<LandedWork>(&row?) {
            files.extend(work.files);
        }
    }
    Ok(files.into_iter().collect())
}

/// The machine's landed tickets, as history for expected cores: the areas of the files they
/// touched, the CPU their records used and the minutes from claim to landing.
pub(super) fn history(conn: &Connection, machine: &str) -> Result<Vec<Worked>> {
    let mut statement = conn.prepare(
        "SELECT landed, claimed_at, landed_at,
           (SELECT COALESCE(SUM(cpu_s), 0) FROM records WHERE records.ticket = tickets.id)
         FROM tickets
         WHERE machine = ?1 AND landed_at IS NOT NULL AND claimed_at IS NOT NULL",
    )?;
    let rows = statement.query_map([machine], |row| {
        Ok((
            row.get::<_, Option<String>>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, f64>(3)?,
        ))
    })?;
    let mut history = Vec::new();
    for row in rows {
        let (landed, claimed_at, landed_at, cpu_s) = row?;
        let work: Option<LandedWork> = landed.and_then(|text| serde_json::from_str(&text).ok());
        let (Ok(claimed_at), Ok(landed_at)) = (
            claimed_at.parse::<Timestamp>(),
            landed_at.parse::<Timestamp>(),
        ) else {
            continue;
        };
        history.push(Worked {
            landed_at,
            areas: areas(&work.map(|w| w.files).unwrap_or_default()),
            core_minutes: cpu_s / 60.0,
            minutes: landed_at.seconds_since(claimed_at) / 60.0,
        });
    }
    Ok(history)
}

use super::{SessionId, fleet};
/// Each worker's last ticket's files, as its machine last reported them.
pub(super) fn last_files(
    conn: &Connection,
    machine: &str,
) -> Result<Vec<(SessionId, Vec<String>)>> {
    let mut last = Vec::new();
    for worker in fleet::workers(conn, machine)? {
        let (Ok(session), Ok(files)) = (
            worker.session.parse::<SessionId>(),
            serde_json::from_str::<Vec<String>>(&worker.files),
        ) else {
            continue;
        };
        last.push((session, files));
    }
    Ok(last)
}
