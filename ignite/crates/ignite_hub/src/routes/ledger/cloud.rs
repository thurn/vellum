//! `GET /ledger?part=cloud`: each landing a cloud session made in the period, for the vizier's
//! rounds, which must say how long cloud gates take and what holds them up. Each line describes
//! the claim that landed the ticket on a `cloud-*` machine:
//!
//! - the provider of the landing session, `codex` or `claude`;
//! - the gate's wall time, from the `disk-sample` record the session sends as its `land` verb
//!   ends, whose `wall_s` is the verb's wall time; landings from before it carried that time
//!   print `not recorded`;
//! - the minutes of builds (records with verb `build`), of check commands (verb `land`), and
//!   queued for cores (their `queued_s`), each summed over the commands of the gate, which run
//!   side by side, so the sums can exceed the gate's wall time;
//! - the most disk (what files on the volume can use, less its lowest free space) and memory the
//!   container used, and the packs it unpacked during the gate, from the same `disk-sample` record;
//! - the startup pack from the claim's `start` sample. Older gate samples can identify a
//!   startup pack by its flag. A seed event alone can also come from a refresh.
//! - the checks that failed in the container but passed on a fleet machine at the same commit
//!   (`ignite_store::hub::container_failures`).
//!
//! The commands of the gate are the session's records stamped within the `land` verb's wall
//! time. Without that time they are those after the session's previous `check` or `land` verb.
//! The part ends with the median gate of the landings whose gate time is recorded.
//!
//! The queries read `history` and `records` through their ticket indexes.

use rusqlite::{Connection, params};
use serde_json::json;

use ignite_core::ids::CloudSessionId;
use ignite_core::protocol::hub::{DiskObservation, PackTaken};
use ignite_core::time::{Timestamp, pacific_offset_minutes};
use ignite_store::hub::container_failures;

use super::{Lines, Period};

/// Dispatch records `landed_at` with the landing session as the history actor, for both
/// primary and companion tickets. Read the claim and machine as of that history entry.
/// The next claim by the same session bounds the grace period for the landing's disk sample.
pub(super) const LANDED_SQL: &str = "
    SELECT t.id, t.landed_at, landing.actor, json_extract(claim.change, '$.claimed_at[1]'),
           (SELECT json_extract(h.change, '$.claimed_at[1]') FROM history h
            WHERE h.ticket = t.id AND h.seq > landing.seq AND h.actor = landing.actor
              AND json_type(h.change, '$.claimed_at[1]') = 'text'
            ORDER BY h.seq LIMIT 1)
    FROM tickets t
    JOIN history landing ON landing.ticket = t.id AND landing.seq = (
        SELECT h.seq FROM history h
        WHERE h.ticket = t.id AND json_extract(h.change, '$.landed_at[1]') = t.landed_at
        ORDER BY h.seq DESC LIMIT 1)
    JOIN history claim ON claim.ticket = t.id AND claim.seq = (
        SELECT h.seq FROM history h
        WHERE h.ticket = t.id AND h.seq <= landing.seq
          AND json_type(h.change, '$.claimed_at') IS NOT NULL
        ORDER BY h.seq DESC LIMIT 1)
    WHERE julianday(t.landed_at) BETWEEN julianday(?1, ?2) AND julianday(?1)
      AND claim.actor = landing.actor AND json_type(claim.change, '$.claimed_at[1]') = 'text'
      AND (SELECT json_extract(h.change, '$.machine[1]') FROM history h
           WHERE h.ticket = t.id AND h.seq <= landing.seq
             AND json_type(h.change, '$.machine') IS NOT NULL
           ORDER BY h.seq DESC LIMIT 1) = 'cloud-' || landing.actor
    ORDER BY t.landed_at, t.id";

/// A ticket's records from its landing cloud session within its claim interval, oldest first.
/// Allows a short grace after `landed_at` because `disk-sample` is stamped as `ignite land` exits,
/// right after `POST /landed` sets `landed_at`. Older records can identify the session by its
/// machine alone.
pub(super) const RECORDS_SQL: &str = "SELECT verb, family, queued_s, wall_s, peak_mb, disk, at \
    FROM records \
    WHERE ticket = ?1 \
      AND machine = 'cloud-' || ?2 AND (session IS NULL OR session = ?2) \
      AND julianday(at) >= julianday(?3) \
      AND julianday(at) <= julianday(?4, '+5 minutes') \
      AND (?5 IS NULL OR julianday(at) < julianday(?5)) \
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
    /// The session that landed the ticket, not one that claimed it earlier.
    session: String,
    landed: Timestamp,
    gate_s: Option<f64>,
    building_s: f64,
    testing_s: f64,
    queued_s: f64,
    disk_bytes: Option<u64>,
    memory_bytes: Option<u64>,
    startup_packs: Option<Vec<PackTaken>>,
    gate_packs: Option<Vec<PackTaken>>,
    container_only: Vec<container_failures::ContainerFailure>,
}

struct LandedTicket {
    id: String,
    landed_at: String,
    session: String,
    claimed_at: String,
    next_claimed_at: Option<String>,
}

pub(super) fn report(conn: &Connection, period: &Period) -> Result<Lines, String> {
    // Read the claim bounds and measurements from the same snapshot.
    let conn = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    let landed = {
        let mut statement = conn.prepare(LANDED_SQL).map_err(|e| e.to_string())?;
        statement
            .query_map(params![period.now, period.since], |row| {
                Ok(LandedTicket {
                    id: row.get(0)?,
                    landed_at: row.get(1)?,
                    session: row.get(2)?,
                    claimed_at: row.get(3)?,
                    next_claimed_at: row.get(4)?,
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
                    &ticket.session,
                    &ticket.claimed_at,
                    &ticket.landed_at,
                    &ticket.next_claimed_at,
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
            &conn,
            &ticket.id,
            &ticket.session,
            &ticket.claimed_at,
            &ticket.landed_at,
        )
        .map_err(|e| e.to_string())?;
        let landed = Timestamp::parse(&ticket.landed_at).unwrap_or(Timestamp::EPOCH);
        landings.push(measure(
            ticket.id,
            ticket.session,
            landed,
            &rows,
            container_only,
        ));
    }
    Ok(lines(&landings))
}

/// The landing's gate: the last `land` verb's records.
fn measure(
    ticket: String,
    session: String,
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
    let (disk_bytes, gate_packs) = match summary.and_then(|row| row.disk.as_ref()) {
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
    let startup_packs = rows
        .iter()
        .filter(|row| {
            row.at <= landed && row.verb == "disk-sample" && row.family.as_deref() == Some("start")
        })
        .find_map(|row| match &row.disk {
            Some(DiskObservation::Progress { packs, .. }) => packs.clone(),
            _ => None,
        })
        .or_else(|| {
            let starts: Vec<_> = gate_packs
                .iter()
                .flatten()
                .filter(|pack| !pack.refresh)
                .cloned()
                .collect();
            (!starts.is_empty()).then_some(starts)
        });
    let memory_bytes = summary
        .map(|row| row.peak_mb)
        .filter(|mb| *mb > 0)
        .map(|mb| u64::try_from(mb).unwrap_or(0) * 1024 * 1024);
    Landing {
        ticket,
        session,
        landed,
        gate_s,
        building_s,
        testing_s,
        queued_s,
        disk_bytes,
        memory_bytes,
        startup_packs,
        gate_packs,
        container_only,
    }
}

/// The provider a cloud session ran on. A Codex thread is a UUID, and every other cloud session
/// is a Claude one.
fn provider(session: &str) -> &'static str {
    let codex = session
        .parse::<CloudSessionId>()
        .is_ok_and(|id| id.is_codex_thread());
    if codex { "codex" } else { "claude" }
}

fn pack_text<'a>(packs: Option<impl Iterator<Item = &'a PackTaken>>) -> String {
    let Some(packs) = packs else {
        return NOT_RECORDED.to_owned();
    };
    let mut packs = packs.peekable();
    if packs.peek().is_none() {
        return "none".to_owned();
    }
    packs
        .map(|pack| {
            let commit = pack.commit.get(..7).unwrap_or(&pack.commit);
            let age = pack.age_seconds.map_or_else(String::new, |s| {
                format!(", age {}h {}m {}s", s / 3600, s / 60 % 60, s % 60)
            });
            let omitted = if pack.omitted.is_empty() {
                String::new()
            } else {
                format!(", without {}", pack.omitted.join(" "))
            };
            format!("{commit} ({} behind{age}{omitted})", pack.behind)
        })
        .collect::<Vec<_>>()
        .join(", ")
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
        let startup_pack = pack_text(landing.startup_packs.as_ref().map(|packs| packs.iter()));
        let refresh_packs = landing
            .gate_packs
            .as_ref()
            .map(|packs| packs.iter().filter(|pack| pack.refresh).collect::<Vec<_>>());
        let refresh = pack_text(refresh_packs.as_ref().map(|packs| packs.iter().copied()));
        let failed: Vec<String> = landing
            .container_only
            .iter()
            .map(|failure| failure.check.clone())
            .collect();
        let landed = ignite_core::shutdown::local_text(
            landing.landed,
            pacific_offset_minutes(landing.landed),
        );
        let provider = provider(&landing.session);
        lines.push(format!(
            "{:8} {provider:6} landed {landed}  gate {}  building {}, testing {}, queued for cores {}  \
             peak disk {}, memory {}  startup pack {startup_pack}  gate refreshes {refresh}  \
             failed only in the container: {}",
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
            "provider": provider,
            "landed_at": landing.landed.to_string(),
            "gate_s": landing.gate_s,
            "building_s": landing.building_s,
            "testing_s": landing.testing_s,
            "queued_s": landing.queued_s,
            "peak_disk_bytes": landing.disk_bytes,
            "peak_memory_bytes": landing.memory_bytes,
            "packs": landing.gate_packs,
            "startup_packs": landing.startup_packs,
            "refresh_packs": refresh_packs,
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
