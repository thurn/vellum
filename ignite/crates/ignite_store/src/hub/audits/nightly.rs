//! One allocation per active family per night. A ticket can claim only its own remainder.

use ignite_core::explore::{Assignment, Lane, Yield, nightly_shares};
use ignite_core::ids::TicketId;
use ignite_core::time::Timestamp;
use ignite_core::tipround::native::{Coverage, Request};
use rusqlite::{Connection, OptionalExtension, params};
use std::collections::BTreeMap;

use super::{invalid, policy};
use crate::Result;
use crate::hub::{fleet_settings, meta, results::parse, tip_coverage::native as native_coverage};

fn capacity(conn: &Connection) -> Result<bool> {
    let cloud = fleet_settings::settings(conn)?.cloud();
    Ok((cloud.enabled && cloud.max_sessions > 0) || cloud.codex_sessions > 0)
}

pub struct Offer {
    pub night: String,
    pub family: String,
    pub commit: String,
    pub cpu_s: f64,
    pub matrix: bool,
}

/// Use the hub's civil night from 9 PM to 6 AM. After midnight it still belongs to the
/// previous evening. Repeated upkeep and a restart use the original commit and weights.
pub fn offers(conn: &Connection, now: Timestamp, offset_minutes: i32) -> Result<Vec<Offer>> {
    let config = policy(conn)?;
    if !config.enabled() || config.nightly_cloud_cpu_hours == 0. {
        return Ok(Vec::new());
    }
    let local = now.plus_seconds(f64::from(offset_minutes) * 60.0 - 21.0 * 3600.);
    let elapsed = local.millis().rem_euclid(86_400_000) as f64 / 1000.;
    if elapsed >= 9.0 * 3600. {
        return Ok(Vec::new());
    }
    let night = local.day();
    let matrices = funded(conn)?;
    let existing: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM audit_nights WHERE night=?1)",
        [&night],
        |r| r.get(0),
    )?;
    if !existing {
        let master: Option<String> = conn
            .query_row(
                "SELECT prefix_sha FROM promoted_commits ORDER BY promoted_at DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .optional()?;
        let Some(sha) = master else {
            return Ok(Vec::new());
        };
        let since = now.plus_seconds(-30. * 86_400.).to_string();
        let mut yields = Vec::new();
        for family in config.families() {
            let (cpu_s, distinct_products) = conn.query_row(
                "SELECT (SELECT total(cpu_s) FROM audit_runs WHERE family=?1 AND finished_at>=?2),
                 (SELECT count(DISTINCT ticket) FROM audit_discoveries WHERE family=?1 AND confirmed_at>=?2)",
                params![family,since], |r| Ok((r.get(0)?,r.get(1)?)))?;
            yields.push(Yield {
                family: family.clone(),
                distinct_products,
                cpu_s,
            });
        }
        let expires = now.plus_seconds(9.0 * 3600. - elapsed).to_string();
        let tx = conn.unchecked_transaction()?;
        let mut remainder = config.nightly_cloud_cpu_hours * 3600.;
        for (name, minutes) in &matrices {
            let limit = f64::from(*minutes) * 60.;
            remainder -= limit;
            if remainder < 0. || config.families().any(|f| f == name) {
                return Err(invalid("invalid nightly matrix allocation"));
            }
            tx.execute(
                "INSERT OR IGNORE INTO audit_nights(night,family,commit_sha,expires,limit_s,matrix)
                VALUES (?1,?2,?3,?4,?5,1)",
                params![night, name, sha, expires, limit],
            )?;
        }
        for (family, share) in nightly_shares(&yields) {
            tx.execute(
                "INSERT OR IGNORE INTO audit_nights(night, family, commit_sha, expires, limit_s)
                VALUES (?1,?2,?3,?4,?5)",
                params![night, family, sha, expires, share * remainder],
            )?;
        }
        tx.commit()?;
    }
    if !capacity(conn)? {
        return Ok(Vec::new());
    }
    let mut rows = conn.prepare("SELECT family,commit_sha,limit_s,matrix FROM audit_nights WHERE night=?1 AND ticket IS NULL AND limit_s>=1 ORDER BY family")?;
    let mut offers = Vec::new();
    for row in rows.query_map([&night], |r| {
        Ok(Offer {
            night: night.clone(),
            family: r.get(0)?,
            commit: r.get(1)?,
            cpu_s: r.get(2)?,
            matrix: r.get(3)?,
        })
    })? {
        let offer = row?;
        if if offer.matrix {
            matrices.contains_key(&offer.family)
        } else {
            config.families().any(|name| name == &offer.family)
        } {
            offers.push(offer);
        }
    }
    Ok(offers)
}

pub fn mark(conn: &Connection, offer: &Offer, ticket: &TicketId) -> Result<()> {
    conn.execute(
        "UPDATE audit_nights SET ticket=?1 WHERE night=?2 AND family=?3 AND ticket IS NULL",
        params![ticket.as_str(), offer.night, offer.family],
    )?;
    Ok(())
}

/// The aggregate shortfall includes offers still waiting for a container and failed work.
pub fn status(conn: &Connection) -> Result<(f64, f64)> {
    Ok(conn.query_row(
        "SELECT total(spent_s), max(0,total(limit_s-spent_s))
        FROM audit_nights WHERE night=(SELECT max(night) FROM audit_nights)",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?)
}

pub(super) fn claim(
    conn: &Connection,
    machine: &str,
    ticket: &TicketId,
    now: Timestamp,
) -> Result<Option<Assignment>> {
    if !capacity(conn)? {
        return Ok(None);
    }
    let row: Option<(String, String, f64, String, bool)> = conn
        .query_row(
            "SELECT family,commit_sha,limit_s-spent_s,expires,matrix FROM audit_nights
         WHERE ticket=?1 AND expires>?2 AND limit_s-spent_s>=1
           AND NOT EXISTS (SELECT 1 FROM audit_runs WHERE ticket=?1 AND finished_at IS NULL)",
            params![ticket.as_str(), now.to_string()],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )
        .optional()?;
    let Some((family, sha, left, expires, is_matrix)) = row else {
        return Ok(None);
    };
    let config = policy(conn)?;
    let lane = if is_matrix {
        if !funded(conn)?.contains_key(&family) {
            return Ok(None);
        }
        Lane::Matrix
    } else if config.differential_families.contains(&family) {
        Lane::Differential
    } else if config.ui_families.contains(&family) {
        Lane::Ui
    } else {
        return Ok(None);
    };
    let commit = sha.parse().map_err(|e| invalid(&e))?;
    let expires = parse::<Timestamp>("night expiry", &expires)?;
    let remain = expires.seconds_since(now);
    // One allowance covers the whole batch. Independent commands share it and
    // the worker also applies the civil deadline to each command.
    let limit = if is_matrix { left } else { left.min(1800.) }.floor() as u32;
    if remain < 1. || limit == 0 || config.nightly_cloud_cpu_hours == 0. {
        return Ok(None);
    }
    let matrix = if is_matrix {
        let Some(job) = native_coverage::claim_cloud(conn, &family, &commit, now)? else {
            return Ok(None);
        };
        Some(job)
    } else {
        None
    };
    let commit = matrix
        .as_ref()
        .and_then(|job| job.target.clone())
        .unwrap_or(commit);
    let packed = matrix
        .as_ref()
        .map(serde_json::to_string)
        .transpose()
        .map_err(|e| invalid(&e))?;
    conn.execute(
        "INSERT INTO audit_runs(machine,assigned_at,commit_sha,lane,family,ticket,matrix_job)
      VALUES (?1,?2,?3,?4,?5,?6,?7)",
        params![
            machine,
            now.to_string(),
            commit.as_str(),
            lane as u8,
            family,
            ticket.as_str(),
            packed
        ],
    )?;
    Ok(Some(Assignment {
        id: conn.last_insert_rowid(),
        commit,
        lane,
        family,
        omitted: None,
        ticket: Some(ticket.clone()),
        max_cpu_s: Some(limit),
        expires: Some(expires),
        matrix,
    }))
}

const MATRIX_MINUTES: &str = "nightly_matrix_minutes";

/// The shared family budget publishes these explicit CPU minutes. There are
/// no allocations before that policy is enabled. Dispatch still checks the
/// current cloud schedule, so removal of a declaration takes effect at once.
pub fn reserve_matrices(conn: &Connection, minutes: &BTreeMap<String, u32>) -> Result<()> {
    meta::put(conn, MATRIX_MINUTES, minutes)
}

fn funded(conn: &Connection) -> Result<BTreeMap<String, u32>> {
    let mut minutes: BTreeMap<String, u32> = meta::get(conn, MATRIX_MINUTES)?.unwrap_or_default();
    if !minutes.is_empty() {
        let active = native_coverage::active(conn)?;
        minutes.retain(|name, limit| {
            *limit > 0
                && active
                    .iter()
                    .any(|row| row.schedule.cloud && row.schedule.family == *name)
        });
    }
    Ok(minutes)
}

pub(super) fn matrix_status(conn: &Connection) -> Result<(f64, f64)> {
    Ok(conn.query_row(
        "SELECT total(spent_s),max(0,total(limit_s-spent_s)) FROM audit_nights
        WHERE night=(SELECT max(night) FROM audit_nights) AND matrix=1",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?)
}

pub(super) fn settle_matrix(
    conn: &Connection,
    done: &ignite_core::explore::Completion,
    now: Timestamp,
) -> Result<()> {
    let job: Option<String> = conn.query_row(
        "SELECT matrix_job FROM audit_runs WHERE id=?1",
        [done.id],
        |r| r.get(0),
    )?;
    let Some(job) = job else {
        return Ok(());
    };
    let held: Coverage = serde_json::from_str(&job).map_err(|e| invalid(&e))?;
    let target = held
        .target
        .as_ref()
        .ok_or_else(|| invalid("missing cloud matrix master"))?;
    let report = match &done.report {
        Some(
            report @ Request::Report {
                family,
                platform,
                attempt,
                target: pin,
                ..
            },
        ) if *family == held.schedule.family
            && *platform == held.schedule.platform
            && *attempt == held.attempt
            && pin == target =>
        {
            report.clone()
        }
        Some(_) => return Err(invalid("wrong cloud matrix result")),
        None => Request::Report {
            family: held.schedule.family,
            platform: held.schedule.platform,
            target: target.clone(),
            attempt: held.attempt,
            passed: 0,
            total: 0,
            failed: None,
            incomplete: Some("nightly job interrupted before a result".into()),
            missing_manifest: false,
        },
    };
    native_coverage::report_cloud(conn, &report, now)
}
