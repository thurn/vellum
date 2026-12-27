//! What one gate has read of the hub's check records, and how long it may still spend reading
//! them. The records only rank the checks, so a gate that cannot read one scores without it.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use ignite_core::ids::InputHash;
use ignite_core::protocol::hub::{CheckFix, CheckStatsReply};
use ignite_core::score::shares::StageHistory;
use ignite_core::score::{self, ProductCatch};
use ignite_core::time::Timestamp;
use ignite_core::traits::{Clock, Result};

use super::sources::{CheckHistory, read_in_parallel};

mod tests_passed;

/// The most time one gate waits for check records, over every page, family and planning pass.
/// A normal read took about 45 s on December 25, 2026, and one had taken 3 minutes and was
/// still going.
const BUDGET: Duration = Duration::from_secs(120);

/// When a gate's reads of the check records must be over.
#[derive(Clone, Copy)]
pub struct Deadline<'a> {
    clock: &'a dyn Clock,
    at: Timestamp,
}

impl<'a> Deadline<'a> {
    pub(crate) fn after(clock: &'a dyn Clock, left: Duration) -> Self {
        let at = clock.now().plus_seconds(left.as_secs_f64());
        Self { clock, at }
    }

    /// The time left, or `None` once there is none.
    #[must_use]
    pub fn remaining(&self) -> Option<Duration> {
        let seconds = self.at.seconds_since(self.clock.now());
        (seconds > 0.0).then(|| Duration::from_secs_f64(seconds))
    }
}

/// What a cached check-history record was read for. Areas are sorted and deduplicated so two
/// passes asking for the same set of areas in a different order share one hub read, while a
/// new area is always fetched.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct StatsKey {
    family: String,
    areas: Vec<String>,
}

impl StatsKey {
    fn normalized_areas(areas: &[String]) -> Vec<String> {
        let mut normalized = areas.to_vec();
        normalized.sort();
        normalized.dedup();
        normalized
    }

    fn new(family: &str, normalized_areas: &[String]) -> Self {
        Self {
            family: family.to_owned(),
            areas: normalized_areas.to_vec(),
        }
    }
}

/// The records one landing's gate passes have read whole, and the time spent reading them.
#[derive(Default)]
pub struct GateHistory {
    pub(super) tests: tests_passed::TestsPassed,
    scoring: Mutex<Spent>,
    discovery: Mutex<BTreeMap<String, (InputHash, StageHistory)>>,
}

#[derive(Default)]
struct Spent {
    time: Duration,
    /// Raw records before `score::use_product_catches`, keyed by `(family, normalized areas)`.
    records: BTreeMap<StatsKey, Arc<CheckStatsReply>>,
    /// A timed out family is still missing. A different set of areas gets its own attempt.
    timed_out: BTreeSet<StatsKey>,
    product_fixes: Option<Result<Vec<CheckFix>>>,
}

impl GateHistory {
    /// Reuse the hub's historical signals across passes with the same listing inputs.
    /// Changed paths and current regression requirements are added by each pass.
    pub(crate) fn stage_history(
        &self,
        history: &dyn CheckHistory,
        family: &str,
        inputs: &InputHash,
    ) -> Option<StageHistory> {
        let mut discovery = self
            .discovery
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some((previous, snapshot)) = discovery.get(family)
            && previous == inputs
        {
            return Some(snapshot.clone());
        }
        discovery.remove(family);
        let snapshot = history.stage_history(family)?;
        discovery.insert(family.to_owned(), (inputs.clone(), snapshot.clone()));
        Some(snapshot)
    }

    /// Keep either the fixes or the failure that spent the timeout. Callers still see
    /// that failure and fall back to scoring without the fixes.
    pub(super) fn product_fixes(
        &self,
        history: &dyn CheckHistory,
        clock: &dyn Clock,
    ) -> Result<Vec<CheckFix>> {
        let mut spent = self.scoring.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(fixes) = &spent.product_fixes {
            return fixes.clone();
        }
        let start = clock.now();
        let fixes = history.product_fixes();
        if fixes.is_ok()
            || clock.now().seconds_since(start) >= history.scoring_timeout().as_secs_f64()
        {
            spent.product_fixes = Some(fixes.clone());
        }
        fixes
    }

    /// Each family's record with only `catches` in its failure counts. Raw records are cached
    /// per `(family, normalized areas)` across planning and recheck passes of one landing, and
    /// `score::use_product_catches` is applied on return so changing catches or areas never
    /// serves stale counts. A family whose whole record could not be read in the time left is
    /// left out and not cached as empty.
    pub(super) fn scoring_stats<'a>(
        &self,
        history: &dyn CheckHistory,
        clock: &dyn Clock,
        families: impl Iterator<Item = &'a str>,
        areas: &[String],
        catches: &[ProductCatch],
    ) -> BTreeMap<String, Arc<CheckStatsReply>> {
        let mut spent = self.scoring.lock().unwrap_or_else(PoisonError::into_inner);
        let families: BTreeSet<&str> = families.collect();
        let key_areas = StatsKey::normalized_areas(areas);
        let missing: Vec<&str> = families
            .iter()
            .copied()
            .filter(|family| {
                let key = StatsKey::new(family, &key_areas);
                !spent.records.contains_key(&key) && !spent.timed_out.contains(&key)
            })
            .collect();
        if !missing.is_empty() && spent.time < BUDGET {
            let started = clock.now();
            let deadline = Deadline::after(clock, BUDGET.saturating_sub(spent.time));
            let timed_out = Mutex::new(Vec::new());
            let timeout = history.scoring_timeout().as_secs_f64();
            let read = read_in_parallel(missing.into_iter(), |family| {
                let start = clock.now();
                let reply = history.stats_by(family, &key_areas, deadline);
                if reply.is_err() && clock.now().seconds_since(start) >= timeout {
                    timed_out
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .push(StatsKey::new(family, &key_areas));
                }
                reply
            });
            spent.timed_out.extend(
                timed_out
                    .into_inner()
                    .unwrap_or_else(PoisonError::into_inner),
            );
            spent.time += Duration::from_secs_f64(clock.now().seconds_since(started).max(0.0));
            for (family, reply) in read {
                spent
                    .records
                    .insert(StatsKey::new(&family, &key_areas), Arc::new(reply));
            }
        }
        families
            .into_iter()
            .filter_map(|family| {
                let raw = spent.records.get(&StatsKey::new(family, &key_areas))?;
                let mut scored = raw.as_ref().clone();
                score::use_product_catches(&mut scored, catches, areas);
                Some((family.to_owned(), Arc::new(scored)))
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "gate_history_tests.rs"]
mod tests;
