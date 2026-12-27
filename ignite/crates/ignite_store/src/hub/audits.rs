//! Audit work is bound to a promoted commit and assigned once per machine.
//! A lease is not coverage. Only an executed report can settle a result.

use std::collections::BTreeMap;

use ignite_core::config::Os;
use ignite_core::explore::{
    Assignment, AuditReply, AuditRequest, Audits, Budget, Completion, Lane,
};
use ignite_core::ids::Commit;
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::time::Timestamp;
use ignite_core::tipround::TipSelection;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use sha2::{Digest, Sha256};

use super::{fleet_settings, meta, results, rows};
use crate::{Result, StoreError};

pub mod nightly;
mod progress;
pub(super) use progress::graduates;
#[cfg(test)]
mod nightly_tests;
#[cfg(test)]
mod tests;

const POLICY: &str = "audit_policy";

fn invalid(error: &(impl ToString + ?Sized)) -> StoreError {
    StoreError::Invalid(error.to_string())
}

pub fn policy(conn: &Connection) -> Result<Audits> {
    Ok(meta::get(conn, POLICY)?.unwrap_or_default())
}

/// A rollback starts no new work. Do not accrue a later debt for the disabled period.
pub fn publish(conn: &Connection, config: &Audits) -> Result<()> {
    if !config.enabled() && policy(conn)?.enabled() {
        conn.execute("DELETE FROM audit_balances", [])?;
        conn.execute("UPDATE audit_runs SET finished_at=assigned_at WHERE ticket IS NULL AND finished_at IS NULL",[])?;
    }
    meta::put(conn, POLICY, config)
}

/// Capture the exact portable and native omissions before the next candidate replaces
/// the shared selection. Leave the expensive sampling for the audit worker's first poll.
pub(super) fn snapshot(conn: &Connection, commit: &Commit) -> Result<()> {
    if policy(conn)?.enabled() {
        conn.execute(
            "DELETE FROM audit_inventories WHERE commit_sha<>?1",
            [commit.as_str()],
        )?;
        conn.execute(
            "INSERT OR IGNORE INTO audit_inventories (commit_sha, selection)
             SELECT ?1, value FROM meta WHERE key = 'tip_selection' AND value ->> '$.commit' = ?1",
            [commit.as_str()],
        )?;
    }
    Ok(())
}

/// Draw independently within each family and platform. The stored population and draw
/// let readers weight a small stratum correctly. A pass already in the result cache,
/// including a run at the landing gate, is not an untested input.
fn sample(conn: &Connection, master: &Commit) -> Result<()> {
    let row: Option<String> = conn.query_row(
        "SELECT selection FROM audit_inventories WHERE commit_sha = ?1 AND selection IS NOT NULL",
        [master.as_str()], |r| r.get(0)
    ).optional()?;
    let Some(text) = row else {
        return Ok(());
    };
    let split: TipSelection = serde_json::from_str(&text).map_err(|e| invalid(&e))?;
    let keys: Vec<_> = split
        .portable
        .after
        .into_iter()
        .chain(split.native.into_values().flatten())
        .collect();
    let stored = results::stored(conn, &keys)?;
    let seed: Vec<u8> = conn.query_row("SELECT randomblob(16)", [], |r| r.get(0))?;
    let mut strata = BTreeMap::<_, Vec<_>>::new();
    for (key, covered) in keys.into_iter().zip(stored) {
        if !covered {
            let encoded = serde_json::to_string(&key).map_err(|e| invalid(&e))?;
            let draw = Sha256::new()
                .chain_update(&seed)
                .chain_update(encoded.as_bytes())
                .finalize();
            strata
                .entry((key.check.family().to_owned(), key.platform))
                .or_default()
                .push((draw, encoded));
        }
    }
    let mut insert = conn.prepare(
        "INSERT OR IGNORE INTO audit_samples
        (commit_sha,family,platform,result_key,population,draw) VALUES (?1,?2,?3,?4,?5,?6)",
    )?;
    for ((family, platform), mut keys) in strata {
        let count = i64::try_from(keys.len()).map_err(|e| invalid(&e))?;
        keys.sort_unstable();
        for (index, (_, key)) in keys.into_iter().take(32).enumerate() {
            insert.execute(params![
                master.as_str(),
                family,
                platform.map_or("", Os::as_str),
                key,
                count,
                i64::try_from(index).map_err(|e| invalid(&e))?
            ])?;
        }
    }
    conn.execute(
        "UPDATE audit_inventories SET selection=NULL WHERE commit_sha=?1",
        [master.as_str()],
    )?;
    Ok(())
}

fn load(conn: &Connection, machine: &str) -> Result<Budget> {
    let saved: Option<String> = conn
        .query_row(
            "SELECT state FROM audit_balances WHERE machine=?1",
            [machine],
            |r| r.get(0),
        )
        .optional()?;
    saved
        .map(|s| serde_json::from_str(&s).map_err(|e| invalid(&e)))
        .transpose()
        .map(Option::unwrap_or_default)
}

fn save(conn: &Connection, machine: &str, budget: &Budget, now: Timestamp) -> Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO audit_balances(machine,state,last_seen,overdue)
        VALUES (?1,?2,?3,?4)",
        params![
            machine,
            serde_json::to_string(budget).map_err(|e| invalid(&e))?,
            now.to_string(),
            budget.overdue(now)
        ],
    )?;
    Ok(())
}

/// A draw that repeatedly used CPU without reporting a result used to block
/// every later draw. Try the least attempted samples first, preserving draw
/// order among peers. A missing tree or a repair that stopped a job says
/// nothing about the sample and does not move it back.
fn next_sample(
    conn: &Connection,
    master: &Commit,
    os: Os,
    now: Timestamp,
) -> Result<Option<(i64, ResultKey)>> {
    let row: Option<(i64, String)> = conn
        .query_row(
            "SELECT s.id, s.result_key FROM audit_samples s
         WHERE s.commit_sha=?1 AND s.completed=0 AND s.platform IN ('',?2)
           AND NOT EXISTS (SELECT 1 FROM audit_runs r WHERE r.sample=s.id
                AND r.finished_at IS NULL AND r.assigned_at>?3)
         ORDER BY (SELECT count(*) FROM audit_runs r WHERE r.sample=s.id
                   AND r.finished_at IS NOT NULL AND r.outcome IS NULL
                   AND r.cpu_s>0 AND r.stopped=0), s.draw, random() LIMIT 1",
            params![
                master.as_str(),
                os.as_str(),
                now.plus_seconds(-3600.).to_string()
            ],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    row.map(|(id, s)| Ok((id, serde_json::from_str(&s).map_err(|e| invalid(&e))?)))
        .transpose()
}

fn next_family(
    conn: &Connection,
    names: &[String],
    available: &[String],
    now: Timestamp,
) -> Result<Option<String>> {
    // The family that spent the least CPU goes first, but a family whose latest run ended
    // without a result goes after every family that has not, the longest-failed first. On
    // 2026-12-13 the `exhaust` family's build failed in a fraction of a second, so it spent
    // the least CPU and took 434 of 469 assignments on one machine while `fuzz` waited.
    let mut best: Option<(Option<String>, f64, i64, &String)> = None;
    for name in names.iter().filter(|f| available.contains(f)) {
        let (cpu, attempts, empty, executed): (f64, i64, Option<String>, Option<String>) = conn
            .query_row(
                "SELECT total(cpu_s), count(*),
                    max(CASE WHEN finished_at IS NOT NULL AND outcome IS NULL THEN assigned_at END),
                    max(CASE WHEN outcome IS NOT NULL THEN assigned_at END)
                FROM audit_runs WHERE family=?1 AND assigned_at>?2 AND ticket IS NULL",
                params![name, now.plus_seconds(-86_400.).to_string()],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )?;
        let failing = empty.filter(|empty| executed.is_none_or(|ok| *empty > ok));
        let score = (failing, cpu, attempts, name);
        if best.as_ref().is_none_or(|old| score < *old) {
            best = Some(score);
        }
    }
    Ok(best.map(|(_, _, _, name)| name.clone()))
}

/// The lanes this worker has something to run in at `master`. Only these accrue debt.
fn lanes_with_work(
    conn: &Connection,
    worker: &Worker<'_>,
    config: &Audits,
    now: Timestamp,
) -> Result<Vec<Lane>> {
    sample(conn, worker.master)?;
    let mut lanes = Vec::new();
    let pending: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM audit_samples
            WHERE commit_sha=?1 AND completed=0 AND platform IN ('',?2))",
        params![worker.master.as_str(), worker.os.as_str()],
        |r| r.get(0),
    )?;
    if pending {
        lanes.push(Lane::Omitted);
    }
    for (lane, names) in [
        (Lane::Differential, &config.differential_families),
        (Lane::Ui, &config.ui_families),
    ] {
        if next_family(conn, names, worker.available, now)?.is_some() {
            lanes.push(lane);
        }
    }
    Ok(lanes)
}

struct Worker<'a> {
    machine: &'a str,
    master: &'a Commit,
    os: Os,
    available: &'a [String],
}

fn choose(
    conn: &Connection,
    worker: &Worker<'_>,
    config: &Audits,
    budget: &Budget,
    now: Timestamp,
) -> Result<Option<Assignment>> {
    if conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM audit_runs WHERE machine=?1
        AND finished_at IS NULL AND assigned_at>?2)",
        params![worker.machine, now.plus_seconds(-3600.).to_string()],
        |r| r.get(0),
    )? {
        return Ok(None);
    }
    for lane in budget.order() {
        let (family, sample_id, omitted) = if lane == Lane::Omitted {
            sample(conn, worker.master)?;
            let Some((id, key)) = next_sample(conn, worker.master, worker.os, now)? else {
                continue;
            };
            (key.check.family().to_owned(), Some(id), Some(key))
        } else {
            let names = if lane == Lane::Ui {
                &config.ui_families
            } else {
                &config.differential_families
            };
            let Some(name) = next_family(conn, names, worker.available, now)? else {
                continue;
            };
            (name, None, None)
        };
        conn.execute(
            "INSERT INTO audit_runs(machine,assigned_at,commit_sha,lane,family,sample)
            VALUES (?1,?2,?3,?4,?5,?6)",
            params![
                worker.machine,
                now.to_string(),
                worker.master.as_str(),
                lane as u8,
                family,
                sample_id
            ],
        )?;
        return Ok(Some(Assignment {
            id: conn.last_insert_rowid(),
            commit: worker.master.clone(),
            lane,
            family,
            omitted,
            ticket: None,
            max_cpu_s: None,
            expires: None,
            matrix: None,
        }));
    }
    Ok(None)
}

fn finish(conn: &Connection, machine: &str, done: &Completion, now: Timestamp) -> Result<()> {
    if !done.cpu_s.is_finite() || done.cpu_s < 0. {
        return Err(invalid("invalid audit CPU time"));
    }
    let outcome = match done.outcome {
        Some(Outcome::Pass) if done.cpu_s > 0. => Some("pass"),
        Some(Outcome::Fail) if done.cpu_s > 0. => Some("fail"),
        _ => None,
    };
    let row = conn
        .query_row(
            "UPDATE audit_runs SET finished_at=?1,cpu_s=?2,outcome=?3,stopped=?6
         WHERE id=?4 AND machine=?5 AND finished_at IS NULL RETURNING lane,sample,ticket",
            params![
                now.to_string(),
                done.cpu_s,
                outcome,
                done.id,
                machine,
                outcome.is_none() && done.stopped
            ],
            |r| {
                Ok((
                    usize::from(r.get::<_, u8>(0)?),
                    r.get::<_, Option<i64>>(1)?,
                    r.get::<_, Option<String>>(2)?,
                ))
            },
        )
        .optional()?;
    let Some((lane, sample, ticket)) = row else {
        return Ok(());
    };
    if let Some(ticket) = ticket {
        nightly::settle_matrix(conn, done, now)?;
        conn.execute(
            "UPDATE audit_nights SET spent_s=spent_s+?1 WHERE ticket=?2",
            params![done.cpu_s, ticket],
        )?;
    } else if outcome.is_some() {
        if let Some(id) = sample {
            conn.execute("UPDATE audit_samples SET completed=1 WHERE id=?1", [id])?;
        }
        let mut budget = load(conn, machine)?;
        budget.charge(Lane::ALL[lane], done.cpu_s, now);
        save(conn, machine, &budget, now)?;
    }
    Ok(())
}

pub fn work(
    conn: &mut Connection,
    machine: &str,
    request: &AuditRequest,
    now: Timestamp,
) -> Result<AuditReply> {
    // Every landing asks for the health before its gate. These requests only read, so
    // they need no write lock, whose holders kept them waiting up to 17 s on 2026-12-23.
    let behavior = match request {
        AuditRequest::Health | AuditRequest::Credits => TransactionBehavior::Deferred,
        _ => TransactionBehavior::Immediate,
    };
    let tx = conn.transaction_with_behavior(behavior)?;
    let config = policy(&tx)?;
    let mut reply = AuditReply::default();
    if let AuditRequest::Finish(done) = request {
        finish(&tx, machine, done, now)?;
    }
    reply.enabled = config.enabled();
    if matches!(request, AuditRequest::Status) {
        progress::read(&tx, &mut reply, now)?;
    }
    if config.enabled() {
        match request {
            AuditRequest::Poll {
                master,
                os,
                cores,
                available,
            } => {
                let verified:bool = tx.query_row(
                    "SELECT EXISTS(SELECT 1 FROM (SELECT prefix_sha FROM promoted_commits ORDER BY promoted_at DESC LIMIT 1) WHERE prefix_sha=?1)",[master.as_str()],|r|r.get(0))?;
                if !verified {
                    return Ok(reply);
                }
                let worker = Worker {
                    machine,
                    master,
                    os: *os,
                    available,
                };
                let lanes = lanes_with_work(&tx, &worker, &config, now)?;
                let mut budget = load(&tx, machine)?;
                budget.accrue(&config, now, *cores, &lanes);
                save(&tx, machine, &budget, now)?;
                reply.assigned = choose(&tx, &worker, &config, &budget, now)?;
                reply.debt_cpu_s = budget.due.iter().map(|v| v.max(0.)).sum();
            }
            AuditRequest::Nightly { ticket } => {
                let claim = nightly::claim(&tx, machine, ticket, now)?;
                match claim {
                    nightly::Claim::Assigned(job) => reply.assigned = Some(*job),
                    nightly::Claim::Finished => {}
                    nightly::Claim::Declined(why) => reply.declined = Some(why),
                }
            }
            AuditRequest::Credits => progress::credits(&tx, &mut reply)?,
            AuditRequest::Health | AuditRequest::Status | AuditRequest::Finish(_) => {}
        }
        (reply.healthy, reply.overdue) = health(&tx, now)?;
        (reply.nightly_cpu_s, reply.nightly_shortfall_s) = nightly::status(&tx)?;
        (reply.matrix_cpu_s, reply.matrix_shortfall_s) = nightly::matrix_status(&tx)?;
    } else if matches!(request, AuditRequest::Nightly { .. }) {
        reply.declined = Some("audits are off: `[audits] persistent_percent` is zero".to_owned());
    }
    tx.commit()?;
    Ok(reply)
}

/// Recompute the age even if the worker is stuck waiting for a preempted
/// command. A fresh activation has no proof until a persistent worker polls.
/// Registered machines that are offline, explicitly off, storage-stuck, or
/// replaced cannot repay their audit balance while unavailable, so their stale
/// debt does not mark healthy online hosts overdue. Likewise, one busy online
/// machine with overdue debt does not mark the fleet overdue while another
/// online machine has polled within the last hour and has no overdue debt.
pub fn health(conn: &Connection, now: Timestamp) -> Result<(bool, bool)> {
    let settings = fleet_settings::settings(conn)?;
    let stuck = fleet_settings::storage_stuck_map(conn)?;
    let available: BTreeMap<String, bool> = {
        let mut stmt = conn.prepare(
            "SELECT id, name, os, cores, memory_mb, families, version, last_seen, cli_apps,
                    replaced_by, train_version, toolchains
             FROM machines",
        )?;
        stmt.query_map([], |row| {
            let machine = rows::Machine {
                id: row.get(0)?,
                name: row.get(1)?,
                os: row.get(2)?,
                cores: row.get(3)?,
                memory_mb: row.get(4)?,
                families: row.get(5)?,
                version: row.get(6)?,
                last_seen: row.get(7)?,
                cli_apps: row.get(8)?,
                replaced_by: row.get(9)?,
                train_version: row.get(10)?,
                toolchains: row.get(11)?,
            };
            let online = machine.replaced_by.is_none()
                && fleet_settings::machine_online_and_active(&machine, &settings, &stuck, now);
            Ok((machine.id, online))
        })?
        .collect::<std::result::Result<_, _>>()?
    };
    let mut active_healthy = false;
    let mut any_overdue = false;
    let mut query = conn.prepare("SELECT machine, state FROM audit_balances")?;
    for row in query.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
        let (machine, state) = row?;
        if available.get(&machine) == Some(&false) {
            continue;
        }
        let budget: Budget = serde_json::from_str(&state).map_err(|e| invalid(&e))?;
        let overdue = budget.overdue(now);
        any_overdue |= overdue;
        let fresh = budget
            .sampled_at
            .is_some_and(|at| (0.0..=3600.).contains(&now.seconds_since(at)));
        active_healthy |= fresh && !overdue;
    }
    Ok((active_healthy, any_overdue && !active_healthy))
}
