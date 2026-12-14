//! The replay evidence of each confirmed product repair, kept when the repair is recorded.
//!
//! `ignite gate replay` judges a repair by the check's exact first failure, the stage that ran
//! it (the control stage) and the check's runs in the 30 days before it. Those come from the
//! `results` cache, which upkeep prunes within days, and from `check_run_days`, kept 35 days.
//! Computed only at replay time, most repairs older than a few days had no exact failure and an
//! unknown control stage. A row here keeps them for [`KEEP_DAYS`], and nothing that prunes the
//! caches deletes it.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension, params};

use ignite_core::time::Timestamp;

use super::replay::{self, Control, Fix, Observation, Prior, Projection};
use super::results::parse;
use crate::Result;

/// How long a repair's evidence is kept after the repair was recorded. Twice the 30-day window
/// that the check pages and replay quality report read.
pub const KEEP_DAYS: f64 = 60.0;

/// What a replay reads for one repair.
pub(super) struct Evidence {
    pub(super) episode: String,
    pub(super) failed: Option<Timestamp>,
    pub(super) start: Option<Timestamp>,
    pub(super) control: Option<Control>,
    pub(super) prior: Option<Prior>,
}

/// Reads kept evidence. A read-only snapshot of a hub older than the table finds none.
pub(super) struct Reader {
    present: bool,
}

impl Reader {
    pub(super) fn new(conn: &Connection) -> Result<Reader> {
        Ok(Reader {
            present: conn.table_exists(None, "repair_evidence")?,
        })
    }

    pub(super) fn find(&self, conn: &Connection, fix: &Fix) -> Result<Option<Evidence>> {
        type Row = (
            String,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<bool>,
            Option<bool>,
            Option<f64>,
        );
        if !self.present {
            return Ok(None);
        }
        let row: Option<Row> = conn
            .prepare_cached(
                "SELECT episode,failed,start,control,prior_gate,prior_candidate,prior_seconds
                 FROM repair_evidence WHERE close_seq=?1 AND check_name=?2 AND source=?3",
            )?
            .query_row(params![fix.seq, fix.check, fix.source], |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                ))
            })
            .optional()?;
        let Some((episode, failed, start, control, gate, candidate, seconds)) = row else {
            return Ok(None);
        };
        let time = |what, text: Option<String>| text.map(|t| parse(what, &t)).transpose();
        Ok(Some(Evidence {
            episode,
            failed: time("failure time", failed)?,
            start: time("window end", start)?,
            control: control.as_deref().map(Control::parse).transpose()?,
            prior: gate.map(|gate| Prior {
                gate,
                candidate: candidate.unwrap_or(false),
                through_seconds: seconds,
            }),
        }))
    }
}

/// Keeps the evidence of every product repair recorded by close `close_seq` of `ticket`. Runs in
/// the transaction that records the close, after its fix outcomes are written.
///
/// Ranking the prior window reads a month of the check's family in `check_run_days`. That
/// happens only for a close with a product repair, a few a day.
pub(super) fn preserve(conn: &Connection, ticket: &str, close_seq: i64) -> Result<()> {
    let fixes = replay::fixes(
        conn,
        "h.ticket=?1 AND h.close_seq=?2",
        &[&ticket, &close_seq],
        i64::MAX,
    )?;
    let mut report = Projection::default();
    let mut starts = Vec::with_capacity(fixes.len());
    let mut first = BTreeMap::<String, Timestamp>::new();
    for fix in &fixes {
        let episode = replay::episode(fix);
        let (failed, start) = replay::failure_and_start(conn, fix)?;
        if let Some(at) = start {
            first
                .entry(episode.clone())
                .and_modify(|old| *old = (*old).min(at))
                .or_insert(at);
        }
        starts.push(start);
        report.rows.push(Observation {
            episode,
            check: fix.check.clone(),
            control: Some(control_at_close(conn, fix, failed)?),
            severe: fix.severe,
            failed,
            prior: None,
        });
    }
    // An episode that earlier repairs share began at the earliest failure of any of them.
    for (episode, at) in &mut first {
        let earlier: Option<String> = conn
            .prepare_cached("SELECT min(start) FROM repair_evidence WHERE episode=?1")?
            .query_row([episode.as_str()], |r| r.get(0))?;
        if let Some(text) = earlier {
            *at = (*at).min(parse("window end", &text)?);
        }
    }
    let report = replay::ranks(conn, report, &first, &BTreeSet::new())?;
    let mut insert = conn.prepare_cached(
        "INSERT OR REPLACE INTO repair_evidence
            (close_seq,check_name,source,ticket,at,episode,failed,start,control,
             prior_gate,prior_candidate,prior_seconds)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
    )?;
    for ((fix, row), start) in fixes.iter().zip(&report.rows).zip(starts) {
        insert.execute(params![
            fix.seq,
            fix.check,
            fix.source,
            fix.ticket,
            fix.closed,
            row.episode,
            row.failed.map(|t| t.to_string()),
            start.map(|t| t.to_string()),
            row.control.map(Control::as_str),
            row.prior.map(|p| p.gate),
            row.prior.map(|p| p.candidate),
            row.prior.and_then(|p| p.through_seconds),
        ])?;
    }
    Ok(())
}

/// The control stage as known when the repair is recorded. Where a replay's rule cannot tell
/// (a commit not yet promoted, or no exact failure), the time of the culprit decides: a
/// regression's commit, or the commit a flaky failure was first seen on. A culprit not promoted
/// by the time of the repair failed before promotion, in the candidate stage. A failure seen
/// after promotion, or with no culprit at all, counts as nightly, the stage that credits the
/// checks with the least.
fn control_at_close(conn: &Connection, fix: &Fix, failed: Option<Timestamp>) -> Result<Control> {
    if let Some(control) = replay::control(conn, fix, failed)? {
        return Ok(control);
    }
    let culprit: Option<(String, Option<String>)> = match fix.source.as_str() {
        // The ticket was filed when the regression was found, so the failure came no later.
        "regression" => fix.bad.clone().map(|bad| {
            let seen = failed.map(|t| t.to_string()).or_else(|| fix.opened.clone());
            (bad, seen)
        }),
        "flaky" => conn
            .prepare_cached(
                "SELECT commit_sha,at FROM flaky WHERE check_name=?1 AND filed=?2
                 ORDER BY at LIMIT 1",
            )?
            .query_row(params![fix.check, fix.ticket], |r| {
                Ok((r.get(0)?, Some(r.get(1)?)))
            })
            .optional()?,
        _ => None,
    };
    let Some((commit, seen)) = culprit else {
        return Ok(Control::Nightly);
    };
    let promoted: Option<String> = conn
        .prepare_cached("SELECT min(promoted_at) FROM promoted_commits WHERE commit_sha=?1")?
        .query_row([&commit], |r| r.get(0))?;
    let Some(promoted) = promoted else {
        return Ok(Control::Candidate);
    };
    let promoted: Timestamp = parse("promotion time", &promoted)?;
    let seen = seen
        .map(|t| parse::<Timestamp>("failure time", &t))
        .transpose()?;
    Ok(match seen {
        Some(seen) if seen < promoted => Control::Candidate,
        _ => Control::Nightly,
    })
}

/// Deletes the evidence of repairs recorded more than [`KEEP_DAYS`] ago; returns how many.
pub fn prune(conn: &Connection, now: Timestamp) -> Result<u64> {
    let cutoff = now.plus_seconds(-KEEP_DAYS * 86_400.0).to_string();
    let deleted = conn.execute("DELETE FROM repair_evidence WHERE at < ?1", [cutoff])?;
    Ok(deleted as u64)
}

#[cfg(test)]
#[path = "replay_evidence_tests.rs"]
mod tests;
