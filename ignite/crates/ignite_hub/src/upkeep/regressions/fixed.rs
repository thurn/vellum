//! Marking a regression fixed after its ticket closed, once its check has passed.
//!
//! A verified tip lists the checks that passed there in `tips.regression_passes`, which can be
//! tens of megabytes of JSON. Upkeep asks every minute, so each tip's list is read at most once
//! in a call, for every regression together, and [`MissedTips`] keeps a later call from reading
//! it again for the same regressions. On December 22, 144 regressions that no tip had cleared
//! each parsed the lists of 28 tips (361 MB) in every pass, which kept one core busy all day.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use rusqlite::{Connection, params};
use serde::Deserialize;

use ignite_store::hub::tips;
use ignite_store::{Result, StoreError};

/// A regression with a closed ticket that only a pass on its own platform can mark fixed.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Candidate {
    check: String,
    platform: String,
    /// When the ticket landed, or closed without a landing. Only tips seen later count.
    since: String,
}

/// The regressions that a tip's list of passes has already been searched for without success.
#[derive(Debug)]
struct Missed {
    /// The length of the list when it was searched. A pass added to the list makes it longer.
    bytes: i64,
    candidates: BTreeSet<Arc<Candidate>>,
}

/// What earlier calls of [`mark_fixed_since`] did not find, by tip. Upkeep keeps it in memory,
/// so a restarted hub reads each list once more.
#[derive(Debug, Default)]
pub struct MissedTips {
    tips: HashMap<String, Missed>,
    /// How many lists of passes were read, for the tests that limit it.
    #[cfg(test)]
    pub(super) reads: usize,
}

/// The parts of a stored `ResultKey` that say which regression it settles.
#[derive(Deserialize)]
struct Pass<'a> {
    #[serde(borrow)]
    check: Cow<'a, str>,
    platform: Option<&'a str>,
}

/// [`mark_fixed_since`] with nothing remembered from an earlier call.
pub fn mark_fixed(conn: &Connection) -> Result<Vec<String>> {
    mark_fixed_since(conn, &mut MissedTips::default())
}

/// Marks fixed each regression whose ticket is closed and whose check has passed since the
/// ticket closed or at a verified tip after the fix. Returns the checks marked.
///
/// A verified tip alone can settle a portable check, including one upkeep switched off
/// before its fix landed. Otherwise upkeep would see the check as an unowned failure.
///
/// A regression filed on one platform counts only passes on that platform. On Dec 14,
/// `client-startup-counts:startup` failed on Linux only, and a macOS pass after its first
/// ticket closed marked the Linux regression fixed. Freeze recovery then took the still-failing
/// Linux check for an unowned failure and refused to wait for the ticket repairing it.
pub fn mark_fixed_since(conn: &Connection, missed: &mut MissedTips) -> Result<Vec<String>> {
    // The third column is whether the regression is settled without reading any tip's passes. A
    // tip that recorded none (NULL) predates them, and settles a regression with no platform.
    let mut select = conn.prepare(
        "SELECT r.check_name, coalesce(r.platform, t.needs_os), EXISTS (
           SELECT 1 FROM results p
           WHERE p.check_name = r.check_name AND p.outcome = 'pass' AND p.at >= t.closed_at
             AND (coalesce(r.platform, t.needs_os) IS NULL
                  OR p.platform = coalesce(r.platform, t.needs_os)))
           OR EXISTS (
           SELECT 1 FROM tips v
           WHERE v.state = 'verified' AND v.seen > coalesce(t.landed_at, t.closed_at)
             AND (coalesce(r.platform, t.needs_os, '') = ''
                  OR (r.platform IS NULL AND v.regression_passes IS NULL))),
           coalesce(t.landed_at, t.closed_at)
         FROM regressions r
         JOIN tickets t ON t.id = r.ticket
         WHERE r.state IN (?1, ?2) AND t.status = 'closed'",
    )?;
    let mut fixed = Vec::new();
    let mut left = BTreeMap::new();
    let mut rows = select.query(params![tips::OPEN, tips::REOPENED])?;
    while let Some(row) = rows.next()? {
        let check: String = row.get(0)?;
        if row.get(2)? {
            fixed.push(check);
        } else if let (Some(platform), Some(since)) = (row.get(1)?, row.get(3)?) {
            let candidate = Candidate {
                check: check.clone(),
                platform,
                since,
            };
            left.insert(check, Arc::new(candidate));
        }
    }
    missed.search(conn, left, &mut fixed)?;
    fixed.sort_unstable();
    for check in &fixed {
        tips::regression_fixed(conn, check)?;
    }
    Ok(fixed)
}

impl MissedTips {
    /// Moves each check in `left` that passed at a verified tip after its fix to `fixed`.
    fn search(
        &mut self,
        conn: &Connection,
        mut left: BTreeMap<String, Arc<Candidate>>,
        fixed: &mut Vec<String>,
    ) -> Result<()> {
        if left.is_empty() {
            self.tips.clear();
            return Ok(());
        }
        // SQLite answers `octet_length` from the row's header, without reading the text.
        let listed = conn
            .prepare(
                "SELECT commit_sha, seen, octet_length(regression_passes) FROM tips
                 WHERE state = 'verified' AND regression_passes IS NOT NULL
                 ORDER BY seen DESC, commit_sha DESC",
            )?
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
            .collect::<rusqlite::Result<Vec<(String, String, i64)>>>()?;
        self.forget_stale(&listed, &left);
        let mut passes =
            conn.prepare("SELECT regression_passes FROM tips WHERE commit_sha = ?1")?;
        for (tip, seen, bytes) in listed {
            if left.is_empty() {
                break;
            }
            let searched = self.tips.get(&tip).map(|missed| &missed.candidates);
            let mut wanted: BTreeMap<String, Arc<Candidate>> = left
                .iter()
                .filter(|(_, candidate)| {
                    candidate.since < seen && !searched.is_some_and(|set| set.contains(*candidate))
                })
                .map(|(check, candidate)| (check.clone(), Arc::clone(candidate)))
                .collect();
            if wanted.is_empty() {
                continue;
            }
            #[cfg(test)]
            {
                self.reads += 1;
            }
            let mut rows = passes.query([&tip])?;
            if let Some(row) = rows.next()?
                && let Some(text) = row.get_ref(0)?.as_str_or_null().map_err(|error| {
                    StoreError::Invalid(format!("passing checks of tip {tip}: {error}"))
                })?
            {
                let listed: Vec<Pass<'_>> = serde_json::from_str(text).map_err(|error| {
                    StoreError::Invalid(format!("passing checks of tip {tip}: {error}"))
                })?;
                for pass in listed {
                    if wanted
                        .get(pass.check.as_ref())
                        .is_some_and(|candidate| pass.platform == Some(&candidate.platform))
                    {
                        wanted.remove(pass.check.as_ref());
                        left.remove(pass.check.as_ref());
                        fixed.push(pass.check.into_owned());
                    }
                }
            }
            self.tips
                .entry(tip)
                .or_insert_with(|| Missed {
                    bytes,
                    candidates: BTreeSet::new(),
                })
                .candidates
                .extend(wanted.into_values());
        }
        Ok(())
    }

    /// Drops what is remembered of a tip whose list has changed, and of regressions that no
    /// longer wait for a pass.
    fn forget_stale(
        &mut self,
        listed: &[(String, String, i64)],
        left: &BTreeMap<String, Arc<Candidate>>,
    ) {
        let lengths: HashMap<&str, i64> = listed
            .iter()
            .map(|(tip, _, bytes)| (tip.as_str(), *bytes))
            .collect();
        self.tips.retain(|tip, missed| {
            missed
                .candidates
                .retain(|candidate| left.get(&candidate.check) == Some(candidate));
            lengths.get(tip.as_str()) == Some(&missed.bytes) && !missed.candidates.is_empty()
        });
    }
}
