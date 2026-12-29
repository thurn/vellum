//! One allocation per active family per night. A ticket can claim only its own remainder.

use ignite_core::explore::{Assignment, Lane, Yield, nightly_shares};
use ignite_core::ids::TicketId;
use ignite_core::time::Timestamp;
use ignite_core::tipround::native::{Coverage, Request};
use rusqlite::{Connection, OptionalExtension, params};
use std::collections::BTreeMap;

use super::{invalid, policy};
use crate::Result;
use crate::hub::{
    fleet, fleet_settings, meta, provider_usage, results::parse,
    tip_coverage::native as native_coverage,
};

pub(crate) const NIGHT_S: f64 = 9. * 3600.;

pub(super) fn capacity(conn: &Connection) -> Result<bool> {
    let cloud = fleet_settings::settings(conn)?.cloud();
    Ok((cloud.enabled && cloud.max_sessions > 0) || cloud.codex_sessions > 0)
}

/// Whether the cloud pool can currently accept nightly or cloud-scheduled work: cloud is enabled
/// in fleet settings, the fleet is not paused, and at least one enabled cloud provider is not on
/// a usage hold.
pub fn cloud_available(conn: &Connection, now: Timestamp) -> Result<bool> {
    if fleet::fleet_pause(conn, now)? != fleet::FleetPause::None {
        return Ok(false);
    }
    let settings = fleet_settings::settings(conn)?;
    let cloud = settings.cloud();
    let held = provider_usage::held(conn, &settings, now)?;
    let claude_ok = cloud.enabled && cloud.max_sessions > 0 && !held.contains_key("claude");
    let codex_ok = cloud.codex_sessions > 0 && !held.contains_key("codex");
    Ok(claude_ok || codex_ok)
}

pub struct Offer {
    pub cloud: bool,
    pub night: String,
    pub family: String,
    pub commit: String,
    pub cpu_s: f64,
    pub matrix: bool,
}

/// How many cores a family in `serial` can keep busy: its checks hold a shared resource (the
/// oracle engines, say) that a machine gives one command at a time.
const SERIAL_CORES: f64 = 1.0;

/// How long a nightly session takes to start, fetch what it needs and build before its first
/// batch. On 2026-12-15 the `oracle-generated` ticket was filed at 9:00 PM Pacific and its first
/// batch started at 10:40 PM.
const SESSION_START_S: f64 = 3600.0;

/// Use the hub's civil night from 9 PM to 6 AM. After midnight it still belongs to the
/// previous evening. Repeated upkeep and a restart use the original commit and weights.
///
/// A family in `serial` runs one command at a time, so one session spends at most
/// [`SERIAL_CORES`] for the rest of the night after [`SESSION_START_S`], and its allowance is
/// capped there. On 2026-12-14 and 2026-12-15 `oracle-generated` was allowed 47,052 and 50,856
/// CPU seconds. Its oracle runs hold a machine-wide lock, so its session used about 1.2 cores
/// and ran 29,125 CPU seconds with a result in seven hours, and the hub reported the family
/// unverified both nights. The rest of a capped share stays unallocated.
pub fn offers(
    conn: &Connection,
    now: Timestamp,
    offset_minutes: i32,
    serial: &std::collections::BTreeSet<String>,
) -> Result<Vec<Offer>> {
    let config = policy(conn)?;
    if !config.enabled() || config.nightly_cloud_cpu_hours == 0. {
        return Ok(Vec::new());
    }
    let local = now.plus_seconds(f64::from(offset_minutes) * 60.0 - 21.0 * 3600.);
    let elapsed = local.millis().rem_euclid(86_400_000) as f64 / 1000.;
    if elapsed >= NIGHT_S {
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
        let Some(sha) = newest_promoted(conn)? else {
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
        let expires = now.plus_seconds(NIGHT_S - elapsed).to_string();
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
        let window = 9.0 * 3600. - elapsed;
        let serial_cap = SERIAL_CORES * (window - SESSION_START_S).max(0.);
        for (family, share) in nightly_shares(&yields) {
            let mut limit = share * remainder;
            if serial.contains(&family) {
                limit = limit.min(serial_cap);
            }
            tx.execute(
                "INSERT OR IGNORE INTO audit_nights(night, family, commit_sha, expires, limit_s)
                VALUES (?1,?2,?3,?4,?5)",
                params![night, family, sha, expires, limit],
            )?;
        }
        tx.commit()?;
    }
    if fleet::fleet_pause(conn, now)? != fleet::FleetPause::None {
        return Ok(Vec::new());
    }
    let cloud = cloud_available(conn, now)?;
    let mut rows = conn.prepare("SELECT family,commit_sha,limit_s,matrix FROM audit_nights WHERE night=?1 AND ticket IS NULL AND limit_s>=1 ORDER BY family")?;
    let mut offers = Vec::new();
    for row in rows.query_map([&night], |r| {
        Ok(Offer {
            cloud,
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

/// The `master` commit promoted last, if any was.
fn newest_promoted(conn: &Connection) -> Result<Option<String>> {
    Ok(conn
        .query_row(
            "SELECT prefix_sha FROM promoted_commits ORDER BY promoted_at DESC LIMIT 1",
            [],
            |r| r.get(0),
        )
        .optional()?)
}

pub fn mark(conn: &Connection, offer: &Offer, ticket: &TicketId) -> Result<()> {
    conn.execute(
        "UPDATE audit_nights SET ticket=?1 WHERE night=?2 AND family=?3 AND ticket IS NULL",
        params![ticket.as_str(), offer.night, offer.family],
    )?;
    Ok(())
}

/// A cloud worker can disappear with an assignment still open. Leave it for the next
/// claim to abandon. Only an outcome (including a failure) proves a batch ran to a result.
pub fn retry_family(
    conn: &Connection,
    ticket: &TicketId,
    now: Timestamp,
) -> Result<Option<String>> {
    let row: Option<(String, String)> = conn
        .query_row(
            "SELECT family, expires FROM audit_nights AS n
         WHERE ticket = ?1 AND matrix = 0 AND limit_s - spent_s >= 1
           AND NOT EXISTS (SELECT 1 FROM audit_runs AS r
                           WHERE r.ticket = n.ticket AND r.outcome IS NOT NULL)",
            [ticket.as_str()],
            |r| r.try_into(),
        )
        .optional()?;
    let Some((family, expires)) = row else {
        return Ok(None);
    };
    let remaining = parse::<Timestamp>("night expiry", &expires)?.seconds_since(now);
    let config = policy(conn)?;
    Ok(((1.0..=NIGHT_S).contains(&remaining)
        && config.enabled()
        && config.nightly_cloud_cpu_hours > 0.
        && config.families().any(|name| name == &family))
    .then_some(family))
}

/// Whether `ticket` is an unfinished nightly audit with less than its expected four-core run
/// time plus one hour left before its night expires.
pub fn is_urgent(conn: &Connection, ticket: &TicketId, now: Timestamp) -> Result<bool> {
    let row: Option<(f64, f64, String)> = conn
        .query_row(
            "SELECT limit_s, spent_s, expires FROM audit_nights WHERE ticket = ?1",
            params![ticket.as_str()],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;
    let Some((limit_s, spent_s, expires)) = row else {
        return Ok(false);
    };
    let left_s = limit_s - spent_s;
    if left_s < 1.0 {
        return Ok(false);
    }
    let expires = parse::<Timestamp>("night expiry", &expires)?;
    let remaining_s = expires.seconds_since(now);
    let expected_s = left_s / 4.0;
    Ok(remaining_s > 0.0 && remaining_s < expected_s + 3600.0)
}

/// The aggregate shortfall includes offers still waiting for a worker and failed work.
pub fn status(conn: &Connection) -> Result<(f64, f64)> {
    Ok(conn.query_row(
        "SELECT total(spent_s), max(0,total(limit_s-spent_s))
        FROM audit_nights WHERE night=(SELECT max(night) FROM audit_nights)",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?)
}

/// What a nightly ticket's request for its next batch gets.
pub(super) enum Claim {
    Assigned(Box<Assignment>),
    /// The allocation is spent, or its matrix passed this night.
    Finished,
    /// Why no batch was given although the allocation is not finished. On 2026-12-13 the
    /// `oracle-nightly` and `exhaust` tickets were closed as "ran 0 batches" with no cause,
    /// because a refusal and a finished allocation looked the same to the command.
    Declined(String),
}

pub(super) fn claim(
    conn: &Connection,
    machine: &str,
    ticket: &TicketId,
    now: Timestamp,
) -> Result<Claim> {
    let declined = |why: String| Ok(Claim::Declined(why));
    if machine.starts_with(ignite_core::config::CLOUD_MACHINE_PREFIX) && !capacity(conn)? {
        return declined("the cloud pool is off".into());
    }
    let row: Option<(String, String, f64, f64, String, bool)> = conn
        .query_row(
            "SELECT family,commit_sha,limit_s,spent_s,expires,matrix FROM audit_nights
             WHERE ticket=?1",
            params![ticket.as_str()],
            |r| r.try_into(),
        )
        .optional()?;
    let Some((family, sha, limit_s, spent_s, expires, is_matrix)) = row else {
        return declined(format!("no nightly allocation names {ticket}"));
    };
    let expires = parse::<Timestamp>("night expiry", &expires)?;
    let night_start = expires.plus_seconds(-NIGHT_S);
    if now < night_start {
        return declined(format!("the {family} allocation opens at {night_start}"));
    }
    let remain = expires.seconds_since(now);
    if remain < 1. {
        return declined(format!(
            "the {family} allocation expired at {expires} with {:.0} of {limit_s:.0} CPU seconds unspent",
            (limit_s - spent_s).max(0.)
        ));
    }
    abandon(conn, ticket, now)?;
    let left = limit_s - spent_s;
    if left < 1. {
        return Ok(Claim::Finished);
    }
    let config = policy(conn)?;
    let lane = if is_matrix {
        if !funded(conn)?.contains_key(&family) {
            return declined(format!(
                "the {family} matrix is no longer funded: no active cloud schedule or nightly minutes name it"
            ));
        }
        Lane::Matrix
    } else if config.differential_families.contains(&family) {
        Lane::Differential
    } else if config.ui_families.contains(&family) {
        Lane::Ui
    } else {
        return declined(format!(
            "{family} is no longer an audit family in `[audits]`"
        ));
    };
    // An exploration batch runs at the newest promoted commit, not at the commit the night was
    // filed with. A night's session runs for hours while `master` keeps moving: on 2026-12-16
    // the `client-autoplay-explore` night was filed at 9 PM Pacific with f88a73aa, and at 2 AM a
    // batch at that commit found a panic that a fix promoted hours earlier had already removed.
    // Workers claimed the findings, rebuilt the current commit, saw them pass and closed the
    // tickets with nothing to do. A finding at the newest commit is one a worker can reproduce.
    // A matrix keeps its pin, because its report covers one commit's whole matrix.
    let sha = if is_matrix {
        sha
    } else {
        newest_promoted(conn)?.unwrap_or(sha)
    };
    let commit = sha.parse().map_err(|e| invalid(&e))?;
    // One allowance covers the whole batch. Independent commands share it and
    // the worker also applies the civil deadline to each command.
    let limit = if is_matrix { left } else { left.min(1800.) }.floor() as u32;
    let matrix = if is_matrix {
        if matrix_passed(conn, &family, night_start, ticket)? {
            return Ok(Claim::Finished);
        }
        let Some(job) = native_coverage::claim_cloud(conn, &family, &commit, expires, now)? else {
            return matrix_idle(conn, &family, now);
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
    Ok(Claim::Assigned(Box::new(Assignment {
        id: conn.last_insert_rowid(),
        commit,
        lane,
        family,
        omitted: None,
        ticket: Some(ticket.clone()),
        max_cpu_s: Some(limit),
        expires: Some(expires),
        matrix,
    })))
}

/// Ends the ticket's runs that never reported. Only the session holding the ticket may ask
/// for its work, and it asks only after sending any result it saved, so an open run belongs
/// to a process that is gone. On 2026-12-13 the cloud session of `oracle-generated` was
/// stopped at its 2-hour limit mid-batch, and that open run would have refused every later
/// request of the ticket for the rest of the night.
pub(super) fn abandon(conn: &Connection, ticket: &TicketId, now: Timestamp) -> Result<()> {
    let mut open =
        conn.prepare("SELECT id,machine FROM audit_runs WHERE ticket=?1 AND finished_at IS NULL")?;
    let runs = open
        .query_map([ticket.as_str()], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for (id, machine) in runs {
        let done = ignite_core::explore::Completion {
            id,
            cpu_s: 0.,
            outcome: None,
            finds: Vec::new(),
            report: None,
            stopped: true,
        };
        super::finish(conn, &machine, &done, now)?;
    }
    Ok(())
}

/// A saved report from yesterday can arrive tonight. Only a pass
/// charged to this allocation finishes its matrix.
fn matrix_passed(
    conn: &Connection,
    family: &str,
    night_start: Timestamp,
    ticket: &TicketId,
) -> Result<bool> {
    Ok(conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM audit_runs WHERE family=?1 AND assigned_at>=?2
         AND ticket=?3 AND outcome='pass')",
        params![family, night_start.to_string(), ticket.as_str()],
        |r| r.get(0),
    )?)
}

/// Explain why an unfinished matrix could not take a lease.
fn matrix_idle(conn: &Connection, family: &str, now: Timestamp) -> Result<Claim> {
    let Some(row) = native_coverage::active(conn)?
        .into_iter()
        .find(|r| r.schedule.cloud && r.schedule.family == family)
    else {
        return Ok(Claim::Declined(format!(
            "the {family} matrix has no active cloud schedule"
        )));
    };
    let why = if row.next_try > now {
        format!(
            "the {family} matrix's last run ended without a result ({}); it may run again after {}",
            row.failure.as_deref().unwrap_or("no reason recorded"),
            row.next_try
        )
    } else {
        format!("the {family} matrix is not due until {}", row.due)
    };
    Ok(Claim::Declined(why))
}

/// One expired allocation and what its runs did, whether or not the family ended verified.
#[derive(Debug, PartialEq)]
pub struct Night {
    pub night: String,
    pub family: String,
    /// The `master` commit promoted when the night was filed. A matrix audits this commit;
    /// exploration batches run at the newest promoted commit when each starts.
    pub commit: String,
    pub matrix: bool,
    /// The nightly ticket that held the allocation, if one was filed.
    pub ticket: Option<String>,
    pub limit_s: f64,
    /// CPU seconds the allocation was charged, including runs that ended without a result.
    pub spent_s: f64,
    /// CPU seconds of runs that ended with a result.
    pub executed_s: f64,
    /// Runs that ended with a result.
    pub batches: i64,
    /// Runs whose result was a pass.
    pub passed: i64,
    /// Runs whose result was a failure.
    pub failed: i64,
    /// Runs that ended without a result, and the CPU seconds they used.
    pub empty: i64,
    pub empty_s: f64,
}

/// The CPU seconds an exploration may leave unexecuted before the night counts as short: the
/// allowance of one batch.
const BATCH_S: f64 = 1800.;

impl Night {
    /// A matrix is short without a result. An exploration is short when it left more than one
    /// batch's allowance unexecuted.
    pub fn is_short(&self) -> bool {
        if self.matrix {
            self.batches == 0
        } else {
            self.executed_s + BATCH_S < self.limit_s
        }
    }

    /// The exact verdict, in words a later night's worker can compare.
    pub fn verdict(&self) -> String {
        if self.matrix {
            return if self.batches == 0 {
                "matrix shortfall: no run ended with a result".to_owned()
            } else if self.passed == 0 && self.failed > 0 {
                let word = if self.failed == 1 {
                    "result"
                } else {
                    "results"
                };
                format!("matrix failed: {} failed {word}", self.failed)
            } else if self.failed > 0 {
                let word = if self.failed == 1 {
                    "result"
                } else {
                    "results"
                };
                format!("matrix passed after {} failed {word}", self.failed)
            } else if self.passed > 0 {
                "matrix passed".to_owned()
            } else {
                "matrix incomplete: no run passed or failed".to_owned()
            };
        }
        if self.is_short() {
            format!(
                "exploration shortfall: {:.0} CPU seconds left unexecuted, more than one \
                 batch's {BATCH_S:.0}",
                self.limit_s - self.executed_s
            )
        } else {
            "exploration complete".to_owned()
        }
    }
}

/// Every allocation whose night expired in the 24 hours before `now`, with its figures, whether
/// it passed or fell short. A cloud worker cannot query the hub, so upkeep publishes these on
/// the nightly ticket.
pub fn expired(conn: &Connection, now: Timestamp) -> Result<Vec<Night>> {
    let mut query = conn.prepare(
        "SELECT n.night,n.family,n.commit_sha,n.matrix,n.ticket,n.limit_s,n.spent_s,
            total(CASE WHEN r.outcome IS NOT NULL THEN r.cpu_s END),
            count(r.outcome),
            count(CASE WHEN r.outcome='pass' THEN 1 END),
            count(CASE WHEN r.outcome='fail' THEN 1 END),
            count(r.id)-count(r.outcome),
            total(CASE WHEN r.outcome IS NULL THEN r.cpu_s END)
         FROM audit_nights n LEFT JOIN audit_runs r ON r.ticket=n.ticket
         WHERE n.expires<=?1 AND n.expires>?2 AND n.limit_s>=1
         GROUP BY n.night,n.family ORDER BY n.night,n.family",
    )?;
    let rows = query.query_map(
        params![now.to_string(), now.plus_seconds(-86_400.).to_string()],
        |r| {
            Ok(Night {
                night: r.get(0)?,
                family: r.get(1)?,
                commit: r.get(2)?,
                matrix: r.get(3)?,
                ticket: r.get(4)?,
                limit_s: r.get(5)?,
                spent_s: r.get(6)?,
                executed_s: r.get(7)?,
                batches: r.get(8)?,
                passed: r.get(9)?,
                failed: r.get(10)?,
                empty: r.get(11)?,
                empty_s: r.get(12)?,
            })
        },
    )?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Families whose night expired in the 24 hours before `now` with the work undone. On
/// 2026-12-13 three of the five families ran almost nothing, and their tickets closed as
/// ordinary work.
pub fn shortfalls(conn: &Connection, now: Timestamp) -> Result<Vec<Night>> {
    Ok(expired(conn, now)?
        .into_iter()
        .filter(Night::is_short)
        .collect())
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
        // A run that ends without a report (its session gave up, or the ticket's next claim
        // abandons it) whose lease the host or a later claim has since replaced has nothing to
        // record: the sweep now runs a newer attempt, possibly on another pin. Reporting its
        // interruption would be refused as a stale report and fail the abandoning claim, so
        // every later claim on the ticket would answer 500 and the run would stay open.
        None if !native_coverage::active(conn)?.iter().any(|row| {
            row.schedule.same_sweep(&held.schedule)
                && row.attempt == held.attempt
                && row.target.as_ref() == Some(target)
        }) =>
        {
            return Ok(());
        }
        // An interrupted cloud run never produced a verdict on the pin. Mark it `stopped: true`
        // so that the sweep keeps its `stalled` state and its pin.
        None => Request::Report {
            family: held.schedule.family.clone(),
            platform: held.schedule.platform,
            target: target.clone(),
            attempt: held.attempt,
            passed: 0,
            found: 0,
            total: 0,
            failed: None,
            incomplete: Some("nightly job interrupted before a result".into()),
            failures: Vec::new(),
            blocked: None,
            missing_manifest: false,
            stopped: true,
            repaired: false,
            cursor: None,
            cpu_ms: 0,
            cleared: Vec::new(),
            finished: false,
        },
    };
    native_coverage::report_lease(conn, &held.schedule, &report, now)
}
