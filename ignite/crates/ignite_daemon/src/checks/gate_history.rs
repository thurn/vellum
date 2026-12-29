//! What one gate has read of the hub's check records, and how long it may still spend reading
//! them. The records only rank the checks, so a gate that cannot read one scores without it.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::time::Duration;

use ignite_core::ids::{InputHash, TicketId};
use ignite_core::protocol::hub::{CheckFix, CheckStatsReply};
use ignite_core::score::shares::StageHistory;
use ignite_core::score::{self, ProductCatch};
use ignite_core::time::Timestamp;
use ignite_core::traits::{Clock, Result};

use super::sources::{CheckHistory, read_in_parallel};
use super::{Checks, OpenTree};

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
    /// How many checks the family's listing names, about as many rows as its record has. 0 when
    /// nobody counted them.
    listed: usize,
    /// Set when a read ended because the record could not be complete in time.
    hopeless: Option<&'a AtomicBool>,
}

impl<'a> Deadline<'a> {
    pub(crate) fn after(clock: &'a dyn Clock, left: Duration) -> Self {
        let at = clock.now().plus_seconds(left.as_secs_f64());
        Self {
            clock,
            at,
            listed: 0,
            hopeless: None,
        }
    }

    /// The same deadline for a family that lists `listed` checks. A read that gives up because
    /// that many rows cannot arrive in time sets `hopeless`.
    fn for_family(self, listed: usize, hopeless: &'a AtomicBool) -> Self {
        Self {
            listed,
            hopeless: Some(hopeless),
            ..self
        }
    }

    /// The same deadline, or `limit` from now when that is sooner.
    pub(crate) fn within(self, limit: Duration) -> Self {
        let sooner = Self::after(self.clock, limit).at;
        Self {
            at: self.at.min(sooner),
            ..self
        }
    }

    /// The time left, or `None` once there is none.
    #[must_use]
    pub fn remaining(&self) -> Option<Duration> {
        let seconds = self.at.seconds_since(self.clock.now());
        (seconds > 0.0).then(|| Duration::from_secs_f64(seconds))
    }
}

/// How fast the pages of one family's record arrive.
///
/// From 10 AM to 2:45 PM Pacific on December 27, 2026, 99 reads of a family's record by cloud
/// landings lasted the whole 30 seconds that a family may take, 38% of the time landings waited
/// for the hub. A record that is not whole is not used, so those landings waited for nothing.
pub(super) struct Pace<'a> {
    deadline: Deadline<'a>,
    asked: Timestamp,
    pub(super) pages: usize,
    rows: usize,
    largest: usize,
    fastest_s: f64,
}

impl<'a> Pace<'a> {
    pub(super) fn new(deadline: Deadline<'a>) -> Self {
        Self {
            deadline,
            asked: deadline.clock.now(),
            pages: 0,
            rows: 0,
            largest: 0,
            fastest_s: f64::INFINITY,
        }
    }

    pub(super) fn asks(&mut self) {
        self.asked = self.deadline.clock.now();
    }

    pub(super) fn read(&mut self, rows: usize) {
        let took = self.deadline.clock.now().seconds_since(self.asked);
        self.fastest_s = self.fastest_s.min(took.max(0.0));
        self.largest = self.largest.max(rows);
        self.rows += rows;
        self.pages += 1;
    }

    /// Whether the rest of the record would miss the deadline even if each page came as fast as
    /// the fastest one so far. The first page also opens the connection, so it decides nothing.
    pub(super) fn is_hopeless(&self) -> bool {
        if self.pages < 2 || self.largest == 0 {
            return false;
        }
        let left = self.deadline.listed.saturating_sub(self.rows);
        let needs_s = left.div_ceil(self.largest) as f64 * self.fastest_s;
        let hopeless = (self.deadline.remaining()).is_none_or(|time| needs_s > time.as_secs_f64());
        if hopeless && let Some(flag) = self.deadline.hopeless {
            flag.store(true, Ordering::Relaxed);
        }
        hopeless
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

/// The records of each landing under way, by its ticket, for the passes that run outside the
/// gate. An entry holds only while its landing holds the records.
#[derive(Default)]
pub(in crate::checks) struct Landings(Mutex<HashMap<TicketId, Weak<GateHistory>>>);

impl Checks {
    pub(crate) fn share_landing_history(&self, ticket: &TicketId, history: &Arc<GateHistory>) {
        let mut landings = self
            .landings
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        landings.retain(|_, held| held.strong_count() > 0);
        landings.insert(ticket.clone(), Arc::downgrade(history));
    }

    /// Has `tree` list its families with the discovery signals that the landing of `ticket`
    /// already read. A replay once read them afresh on every pass, and a record that had
    /// gained another landing's result changed the listing hash, so the replay listed the
    /// family again.
    pub(crate) fn reuse_discovery(&self, ticket: Option<&TicketId>, tree: &mut OpenTree) {
        let landings = self
            .landings
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        tree.signals.discovery = ticket.and_then(|ticket| landings.get(ticket)?.upgrade());
    }
}

/// The records one landing's gate passes have read whole, and the time spent reading them.
#[derive(Default)]
pub struct GateHistory {
    pub(super) tests: tests_passed::TestsPassed,
    pub(super) candidate_listings: super::listings::CandidateListings,
    scoring: Mutex<Spent>,
    discovery: Mutex<BTreeMap<String, (InputHash, StageHistory)>>,
}

#[derive(Default)]
struct Spent {
    time: Duration,
    /// Raw records before `score::use_product_catches`, keyed by `(family, normalized areas)`.
    records: BTreeMap<StatsKey, Arc<CheckStatsReply>>,
    /// Families whose record timed out or could not be whole in time. They are still missing. A
    /// different set of areas gets its own attempt.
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
    /// left out and not cached as empty. Each family comes with how many checks it lists.
    pub(super) fn scoring_stats<'a>(
        &self,
        history: &dyn CheckHistory,
        clock: &dyn Clock,
        families: impl Iterator<Item = (&'a str, usize)>,
        areas: &[String],
        catches: &[ProductCatch],
    ) -> BTreeMap<String, Arc<CheckStatsReply>> {
        let mut spent = self.scoring.lock().unwrap_or_else(PoisonError::into_inner);
        let families: BTreeMap<&str, usize> = families.collect();
        let key_areas = StatsKey::normalized_areas(areas);
        let missing: Vec<&str> = families
            .keys()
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
                let hopeless = AtomicBool::new(false);
                let deadline = deadline.for_family(families[family], &hopeless);
                let reply = history.stats_by(family, &key_areas, deadline);
                let gave_up = hopeless.load(Ordering::Relaxed);
                if reply.is_err() && (gave_up || clock.now().seconds_since(start) >= timeout) {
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
            .into_keys()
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
