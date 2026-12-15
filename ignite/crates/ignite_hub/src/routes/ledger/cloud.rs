//! `GET /ledger?part=cloud`: each landing a cloud session made in the period, for the vizier's
//! rounds, which must say how long cloud gates take and what holds them up. A landing is a
//! cloud landing when a `cloud-*` machine posted records under its ticket. Its line gives:
//!
//! - the gate's wall time, from the `disk-sample` record the session sends as its `land` verb
//!   ends, whose `wall_s` is the verb's wall time; landings from before it carried that time
//!   print `not recorded`;
//! - the minutes of builds (records with verb `build`), of check commands (verb `land`), and
//!   queued for cores (their `queued_s`), each summed over the commands of the gate, which run
//!   side by side, so the sums can exceed the gate's wall time;
//! - the most disk (the volume's size less its lowest free space) and memory the container used,
//!   and whether it unpacked a build pack from the mirror during the gate, from the same
//!   `disk-sample` record (`not recorded` where the session did not send them);
//! - the checks that failed in the container but passed on a fleet machine at the same commit
//!   (`ignite_store::hub::container_failures`).
//!
//! The commands of the gate are the session's records stamped within the `land` verb's wall
//! time. Without that time they are those after the session's previous `check` or `land` verb.
//! The part ends with the median gate of the landings whose gate time is recorded.
//!
//! The queries read `records` through its ticket index, a few hundred rows per landing.

use rusqlite::{Connection, params};
use serde_json::json;

use ignite_core::protocol::hub::{DiskObservation, PackTaken};
use ignite_core::time::{Timestamp, pacific_offset_minutes};
use ignite_store::hub::container_failures;

use super::{Lines, Period};

/// The tickets that landed in the period on a cloud machine (or with no recorded machine for
/// legacy rows), oldest landing first.
pub(super) const LANDED_SQL: &str = "SELECT id, landed_at, machine, session, claimed_at \
    FROM tickets \
    WHERE julianday(landed_at) >= julianday(?1, ?2) AND julianday(landed_at) <= julianday(?1) \
      AND (machine IS NULL OR machine GLOB 'cloud-*') \
      AND (claimed_at IS NULL OR julianday(claimed_at) <= julianday(landed_at)) \
    ORDER BY landed_at, id";

/// A ticket's records from its landing cloud session within its claim interval, oldest first.
/// Allows a short grace after `landed_at` because `disk-sample` is stamped as `ignite land` exits,
/// right after `POST /landed` sets `landed_at`.
pub(super) const RECORDS_SQL: &str = "SELECT verb, family, queued_s, wall_s, peak_mb, disk, at \
    FROM records \
    WHERE ticket = ?1 \
      AND ((?2 IS NULL AND machine GLOB 'cloud-*') OR machine = ?2) \
      AND (?3 IS NULL OR session IS NULL OR session = ?3) \
      AND (?4 IS NULL OR julianday(at) >= julianday(?4)) \
      AND julianday(at) <= julianday(?5, '+5 minutes') \
    ORDER BY at, id";

const NOT_RECORDED: &str = "not recorded";
const GB: f64 = 1_073_741_824.0;

/// One record of a cloud session, as the part reads it.
struct Row {
    verb: String,
    family: Option<String>,
    queued_s: f64,
    wall_s: f64,
    peak_mb: i64,
    disk: Option<DiskObservation>,
    at: Timestamp,
}

impl Row {
    /// The record a `check` or `land` verb sends as it ends.
    fn ends_verb(&self) -> bool {
        self.verb == "disk-sample" && matches!(self.family.as_deref(), Some("check" | "land"))
    }
}

/// One cloud landing's measurements.
struct Landing {
    ticket: String,
    landed: Timestamp,
    gate_s: Option<f64>,
    building_s: f64,
    testing_s: f64,
    queued_s: f64,
    disk_bytes: Option<u64>,
    memory_bytes: Option<u64>,
    packs: Option<Vec<PackTaken>>,
    container_only: Vec<container_failures::ContainerFailure>,
}

struct LandedTicket {
    id: String,
    landed_at: String,
    machine: Option<String>,
    session: Option<String>,
    claimed_at: Option<String>,
}

pub(super) fn report(conn: &Connection, period: &Period) -> Result<Lines, String> {
    let landed = {
        let mut statement = conn.prepare(LANDED_SQL).map_err(|e| e.to_string())?;
        statement
            .query_map(params![period.now, period.since], |row| {
                Ok(LandedTicket {
                    id: row.get(0)?,
                    landed_at: row.get(1)?,
                    machine: row.get(2)?,
                    session: row.get(3)?,
                    claimed_at: row.get(4)?,
                })
            })
            .and_then(Iterator::collect::<rusqlite::Result<Vec<_>>>)
            .map_err(|e| e.to_string())?
    };
    let mut records = conn.prepare(RECORDS_SQL).map_err(|e| e.to_string())?;
    let mut landings = Vec::new();
    for ticket in landed {
        let rows = records
            .query_map(
                params![
                    &ticket.id,
                    &ticket.machine,
                    &ticket.session,
                    &ticket.claimed_at,
                    &ticket.landed_at,
                ],
                |row| {
                    let disk: Option<String> = row.get(5)?;
                    let at: String = row.get(6)?;
                    Ok(Row {
                        verb: row.get(0)?,
                        family: row.get(1)?,
                        queued_s: row.get(2)?,
                        wall_s: row.get(3)?,
                        peak_mb: row.get(4)?,
                        disk: disk.and_then(|text| serde_json::from_str(&text).ok()),
                        at: Timestamp::parse(&at).unwrap_or(Timestamp::EPOCH),
                    })
                },
            )
            .and_then(Iterator::collect::<rusqlite::Result<Vec<_>>>)
            .map_err(|e| e.to_string())?;
        if rows.is_empty() {
            continue;
        }
        let container_only = container_failures::for_landing(
            conn,
            &ticket.id,
            ticket.session.as_deref(),
            ticket.claimed_at.as_deref(),
            &ticket.landed_at,
        )
        .map_err(|e| e.to_string())?;
        let landed = Timestamp::parse(&ticket.landed_at).unwrap_or(Timestamp::EPOCH);
        landings.push(measure(ticket.id, landed, &rows, container_only));
    }
    Ok(lines(&landings))
}

/// The landing's gate: the last `land` verb's records.
fn measure(
    ticket: String,
    landed: Timestamp,
    rows: &[Row],
    container_only: Vec<container_failures::ContainerFailure>,
) -> Landing {
    let end = rows
        .iter()
        .rposition(|row| row.ends_verb() && row.family.as_deref() == Some("land"));
    let summary = end.map(|index| &rows[index]);
    let gate_s = summary.map(|row| row.wall_s).filter(|wall| *wall > 0.0);
    let start = match (summary, gate_s) {
        (Some(summary), Some(wall)) => Some(summary.at.plus_seconds(-wall)),
        // The previous verb's end, for a landing from before the verb's time was sent.
        _ => rows[..end.unwrap_or(rows.len())]
            .iter()
            .rev()
            .find(|row| row.ends_verb())
            .map(|row| row.at),
    };
    let gate = rows.iter().filter(|row| {
        start.is_none_or(|start| row.at >= start) && summary.is_none_or(|end| row.at <= end.at)
    });
    let (mut building_s, mut testing_s, mut queued_s) = (0.0, 0.0, 0.0);
    for row in gate {
        match row.verb.as_str() {
            "build" => building_s += row.wall_s,
            "land" => testing_s += row.wall_s,
            _ => continue,
        }
        queued_s += row.queued_s;
    }
    let (disk_bytes, packs) = match summary.and_then(|row| row.disk.as_ref()) {
        Some(DiskObservation::Progress {
            min_free_bytes,
            total_bytes,
            packs,
        }) => (
            total_bytes
                .zip(*min_free_bytes)
                .map(|(total, free)| total.saturating_sub(free)),
            packs.clone(),
        ),
        _ => (None, None),
    };
    let memory_bytes = summary
        .map(|row| row.peak_mb)
        .filter(|mb| *mb > 0)
        .map(|mb| u64::try_from(mb).unwrap_or(0) * 1024 * 1024);
    Landing {
        ticket,
        landed,
        gate_s,
        building_s,
        testing_s,
        queued_s,
        disk_bytes,
        memory_bytes,
        packs,
        container_only,
    }
}

fn lines(landings: &[Landing]) -> Lines {
    let minutes = |seconds: f64| format!("{:.1} min", seconds / 60.0);
    let gigabytes = |bytes: Option<u64>| {
        bytes.map_or_else(
            || NOT_RECORDED.to_owned(),
            |bytes| format!("{:.1} GB", bytes as f64 / GB),
        )
    };
    let mut lines = Vec::new();
    let mut data = Vec::new();
    for landing in landings {
        let pack = match &landing.packs {
            None => NOT_RECORDED.to_owned(),
            Some(packs) if packs.is_empty() => "none".to_owned(),
            Some(packs) => packs
                .iter()
                .map(|pack| {
                    let commit = pack.commit.get(..7).unwrap_or(&pack.commit);
                    format!("{commit} ({} behind)", pack.behind)
                })
                .collect::<Vec<_>>()
                .join(", "),
        };
        let failed: Vec<String> = landing
            .container_only
            .iter()
            .map(|failure| failure.check.clone())
            .collect();
        let landed = ignite_core::shutdown::local_text(
            landing.landed,
            pacific_offset_minutes(landing.landed),
        );
        lines.push(format!(
            "{:8} landed {landed}  gate {}  building {}, testing {}, queued for cores {}  \
             peak disk {}, memory {}  fresh pack {pack}  failed only in the container: {}",
            landing.ticket,
            landing
                .gate_s
                .map_or_else(|| NOT_RECORDED.to_owned(), minutes),
            minutes(landing.building_s),
            minutes(landing.testing_s),
            minutes(landing.queued_s),
            gigabytes(landing.disk_bytes),
            gigabytes(landing.memory_bytes),
            if failed.is_empty() {
                "none".to_owned()
            } else {
                failed.join(", ")
            },
        ));
        data.push(json!({
            "ticket": landing.ticket,
            "landed_at": landing.landed.to_string(),
            "gate_s": landing.gate_s,
            "building_s": landing.building_s,
            "testing_s": landing.testing_s,
            "queued_s": landing.queued_s,
            "peak_disk_bytes": landing.disk_bytes,
            "peak_memory_bytes": landing.memory_bytes,
            "packs": landing.packs.as_ref().map(|packs| packs.iter().map(|pack| json!({
                "commit": pack.commit, "behind": pack.behind, "bytes": pack.bytes,
            })).collect::<Vec<_>>()),
            "container_only": landing.container_only.iter().map(|failure| json!({
                "check": failure.check, "commit": failure.commit,
            })).collect::<Vec<_>>(),
        }));
    }
    let mut gates: Vec<f64> = landings.iter().filter_map(|l| l.gate_s).collect();
    gates.sort_by(f64::total_cmp);
    let median = median(&gates);
    lines.push(match median {
        Some(median) => format!(
            "{} cloud landings, median gate {} over the {} with gate time recorded",
            landings.len(),
            minutes(median),
            gates.len()
        ),
        None => format!(
            "{} cloud landings, median gate not recorded: none has its gate time",
            landings.len()
        ),
    });
    let data = json!({ "landings": data, "median_gate_s": median });
    (lines, data)
}

/// The middle of sorted `values`, or the mean of the two middle ones.
fn median(values: &[f64]) -> Option<f64> {
    let middle = values.len() / 2;
    match values.len() {
        0 => None,
        n if n % 2 == 1 => Some(values[middle]),
        _ => Some(f64::midpoint(values[middle - 1], values[middle])),
    }
}

#[cfg(test)]
#[path = "cloud_tests.rs"]
mod tests;
