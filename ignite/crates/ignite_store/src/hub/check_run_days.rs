//! How many times each check ran and failed on each day, by where it ran (its [`RunStage`]).
//!
//! The result cache (`results`) keeps one row per input hash, is pruned within a week, and does
//! not say whether a run was a landing gate, a tip round or an agent's own test. This table is
//! written as each result is stored ([`super::results::store`]) and answers which checks run
//! where: whether a check guards the gate, holds `master` in a tip round, runs only after
//! `master` moves, or runs only when an agent asks for it.

use rusqlite::{Connection, Transaction, params};

use ignite_core::protocol::hub::{CheckState, RunStage};
use ignite_core::time::Timestamp;

use crate::hub::checks::state_from;
use crate::{Result, StoreError};

/// The longest lookback for daily run counts. At the December 2026 rate, keeping 35 days
/// would take about 5 GB including the index.
pub const KEEP_DAYS: u32 = 14;

/// A single expired day can contain hundreds of thousands of rows. Release the writer
/// between batches and let the next upkeep pass continue.
const DELETE_BATCH: i64 = 5_000;

/// Keep the entire UTC day that contains the start of the longest window.
pub fn first_day(now: Timestamp) -> String {
    now.plus_seconds(-f64::from(KEEP_DAYS) * 86_400.0).day()
}

/// What a result from a daemon that did not send its stage is stored under.
const UNKNOWN: &str = "unknown";

/// The stored text of a stage; `None` is a result whose daemon did not say.
fn stage_text(stage: Option<RunStage>) -> &'static str {
    stage.map_or(UNKNOWN, RunStage::as_str)
}

fn stage_from(text: &str) -> Result<Option<RunStage>> {
    if text == UNKNOWN {
        return Ok(None);
    }
    RunStage::ALL
        .into_iter()
        .find(|stage| stage.as_str() == text)
        .map(Some)
        .ok_or_else(|| StoreError::Invalid(format!("stored run stage {text:?}")))
}

/// The SQL rank of a stored stage: its place in [`RunStage::ALL`], strictest first, with
/// `unknown` after every known stage.
const RANK: &str = "CASE stage WHEN 'gate' THEN 0 WHEN 'tipbefore' THEN 1 WHEN 'tipafter' THEN 2
     WHEN 'agent' THEN 3 WHEN 'other' THEN 4 ELSE 5 END";

/// The index in [`RunStage::ALL`] of a known stage's rank; `None` for `unknown`.
fn stage_index(rank: i64) -> Option<usize> {
    usize::try_from(rank)
        .ok()
        .filter(|&index| index < RunStage::ALL.len())
}

/// Counts one stored run of `check` on `now`'s UTC day in `stage`, and its CPU seconds. Called
/// by [`super::results::store`] inside its transaction.
pub(crate) fn count(
    tx: &Transaction<'_>,
    check: &str,
    stage: Option<RunStage>,
    failed: bool,
    cpu_s: f64,
    now: Timestamp,
) -> Result<()> {
    if failed {
        tx.prepare_cached("DELETE FROM nightly_streak WHERE check_name=?1")?
            .execute([check])?;
    }
    tx.prepare_cached(
        "INSERT INTO check_run_days (day, check_name, stage, runs, failures, cpu_s)
         VALUES (?1, ?2, ?3, 1, ?4, ?5)
         ON CONFLICT (day, check_name, stage) DO UPDATE SET
           runs = runs + 1, failures = failures + excluded.failures, cpu_s = cpu_s + excluded.cpu_s",
    )?
    .execute(params![
        now.day(),
        check,
        stage_text(stage),
        i64::from(failed),
        cpu_s
    ])?;
    Ok(())
}

/// Deletes one batch of rows for days more than [`KEEP_DAYS`] days before `now`; returns how many.
/// Hub upkeep calls it on every pass.
pub fn prune(conn: &Connection, now: Timestamp) -> Result<u64> {
    let deleted = conn.execute(
        "DELETE FROM check_run_days WHERE (day, check_name, stage) IN (
           SELECT day, check_name, stage FROM check_run_days WHERE day < ?1 LIMIT ?2)",
        params![first_day(now), DELETE_BATCH],
    )?;
    Ok(deleted as u64)
}

/// One family's checks, each counted once: by the strictest stage it ran in during the window,
/// or as not run.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FamilyStages {
    pub family: String,
    /// The checks whose strictest stage was each of [`RunStage::ALL`], in that order.
    pub stages: [u64; 5],
    /// The checks that ran only in results whose daemon did not say where.
    pub unknown: u64,
    /// The checks that did not run in the window and are not switched off.
    pub not_run: u64,
    /// The checks that did not run in the window and are switched off.
    pub off: u64,
}

impl FamilyStages {
    /// How many checks ran with `stage` as their strictest stage.
    pub fn count(&self, stage: RunStage) -> u64 {
        let index = RunStage::ALL.iter().position(|s| *s == stage);
        index.map_or(0, |index| self.stages[index])
    }
}

/// Every family in `checks`, by name, with its checks counted by the strictest stage each ran
/// in on `since_day` (`YYYY-MM-DD`, UTC) or later: gate, then tip before the move, tip after it,
/// agent, other, and unknown last. A check that did not run counts as not run, or as off when
/// it is switched off. Runs of checks no family lists any longer are left out.
pub fn by_family(conn: &Connection, since_day: &str) -> Result<Vec<FamilyStages>> {
    let mut select = conn.prepare_cached(&format!(
        "WITH ran AS (
           SELECT check_name, MIN({RANK}) AS rank FROM check_run_days
           WHERE day >= ?1 GROUP BY check_name)
         SELECT c.family, ran.rank, c.state = 'off', COUNT(*)
         FROM checks c LEFT JOIN ran ON ran.check_name = c.name
         GROUP BY c.family, ran.rank, c.state = 'off'
         ORDER BY c.family"
    ))?;
    let rows = select.query_map(params![since_day], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, Option<i64>>(1)?,
            row.get::<_, bool>(2)?,
            row.get::<_, i64>(3)?,
        ))
    })?;
    let mut families: Vec<FamilyStages> = Vec::new();
    for row in rows {
        let (family, rank, off, checks) = row?;
        let checks = u64::try_from(checks).unwrap_or_default();
        if families.last().is_none_or(|last| last.family != family) {
            families.push(FamilyStages {
                family,
                ..FamilyStages::default()
            });
        }
        let entry = families.last_mut().expect("pushed above");
        match rank {
            None if off => entry.off += checks,
            None => entry.not_run += checks,
            Some(rank) => match stage_index(rank) {
                Some(index) => entry.stages[index] += checks,
                None => entry.unknown += checks,
            },
        }
    }
    Ok(families)
}

/// One check's runs in one stage over a window.
#[derive(Clone, Debug, PartialEq)]
pub struct StageRuns {
    /// `None` for results whose daemon did not say where they ran.
    pub stage: Option<RunStage>,
    pub runs: u64,
    pub failures: u64,
    pub cpu_s: f64,
}

/// One check of a family, with its runs in each stage it ran in.
#[derive(Clone, Debug, PartialEq)]
pub struct CheckStages {
    pub check: String,
    pub off: bool,
    /// Strictest stage first, unknown last; empty when the check did not run in the window.
    pub stages: Vec<StageRuns>,
}

/// Each check `family` lists, by name, with its runs, failures and CPU seconds in each stage on
/// `since_day` (`YYYY-MM-DD`, UTC) or later.
pub fn by_check(conn: &Connection, family: &str, since_day: &str) -> Result<Vec<CheckStages>> {
    let mut select = conn.prepare_cached(&format!(
        "SELECT c.name, c.state, d.stage, SUM(d.runs), SUM(d.failures), SUM(d.cpu_s)
         FROM checks c
         LEFT JOIN check_run_days d ON d.check_name = c.name AND d.day >= ?2
         WHERE c.family = ?1
         GROUP BY c.name, d.stage
         ORDER BY c.name, {RANK}"
    ))?;
    let rows = select.query_map(params![family, since_day], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, Option<String>>(2)?,
            row.get::<_, Option<i64>>(3)?,
            row.get::<_, Option<i64>>(4)?,
            row.get::<_, Option<f64>>(5)?,
        ))
    })?;
    let mut checks: Vec<CheckStages> = Vec::new();
    for row in rows {
        let (check, check_state, stage, runs, failures, cpu_s) = row?;
        if checks.last().is_none_or(|last| last.check != check) {
            checks.push(CheckStages {
                check,
                off: state_from(&check_state)? == CheckState::Off,
                stages: Vec::new(),
            });
        }
        let Some(stage) = stage else { continue };
        let entry = checks.last_mut().expect("pushed above");
        entry.stages.push(StageRuns {
            stage: stage_from(&stage)?,
            runs: u64::try_from(runs.unwrap_or_default()).unwrap_or_default(),
            failures: u64::try_from(failures.unwrap_or_default()).unwrap_or_default(),
            cpu_s: cpu_s.unwrap_or_default(),
        });
    }
    Ok(checks)
}

#[cfg(test)]
#[path = "check_run_days_tests.rs"]
mod tests;

/// Only historical failures and product catches affect discovery. An index
/// of the small set of failures avoids scanning a whole matrix per gate.
pub fn stage_history(
    conn: &Connection,
    family: &str,
    now: Timestamp,
) -> Result<ignite_core::score::shares::StageHistory> {
    let mut history = ignite_core::score::shares::StageHistory::default();
    let since = first_day(now);
    let mut failures=conn.prepare_cached("SELECT DISTINCT check_name FROM check_run_days WHERE failures>0 AND day>=?1 AND (substr(check_name,1,instr(check_name,':')-1)=?2 OR substr(check_name,1,instr(check_name,':')-1)=?3)")?;
    let nightly = format!("{family}-nightly");
    for name in failures.query_map(params![since, family, nightly], |r| r.get::<_, String>(0))? {
        // Existing listing adapters read this wire name even with a shorter history.
        history.failed_30d.insert(name?);
    }
    let mut catches = std::collections::BTreeMap::<_, u32>::new();
    for fix in super::fix_outcomes::products(conn)? {
        if (fix.check.family() == family || fix.check.family() == nightly)
            && (0.0..30. * 86400.).contains(&now.seconds_since(fix.at))
        {
            *catches.entry(fix.check).or_default() += 1;
        }
    }
    let mut observed=conn.prepare_cached("SELECT coalesce(total(cpu_s)/nullif(sum(runs),0),1) FROM check_run_days WHERE check_name=?1 AND day>=?2")?;
    for (check, caught) in catches {
        let cost: f64 = observed.query_row(params![check.as_str(), since], |r| r.get(0))?;
        history
            .scores
            .insert(check.to_string(), f64::from(caught) / cost.max(0.000_001));
    }
    Ok(history)
}
