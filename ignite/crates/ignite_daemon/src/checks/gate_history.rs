//! What one gate has read of the hub's check records, and how long it may still spend reading
//! them. The records only rank the checks, so a gate that cannot read one scores without it.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use ignite_core::protocol::hub::CheckStatsReply;
use ignite_core::score::{self, ProductCatch};
use ignite_core::time::Timestamp;
use ignite_core::traits::Clock;

use super::sources::{CheckHistory, read_in_parallel};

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

/// The records one gate has read whole, and the time it has spent reading.
#[derive(Default)]
pub(super) struct GateHistory(Mutex<Spent>);

#[derive(Default)]
struct Spent {
    time: Duration,
    records: BTreeMap<String, Arc<CheckStatsReply>>,
}

impl GateHistory {
    /// Each family's record with only product catches in its failure counts. A family this
    /// gate has read is not asked for again, so every call must name the same `areas` and
    /// `catches`. A family whose whole record could not be read in the time left is left out.
    pub(super) fn scoring_stats<'a>(
        &self,
        history: &dyn CheckHistory,
        clock: &dyn Clock,
        families: impl Iterator<Item = &'a str>,
        areas: &[String],
        catches: &[ProductCatch],
    ) -> BTreeMap<String, Arc<CheckStatsReply>> {
        let mut spent = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let families: BTreeSet<&str> = families.collect();
        let missing: Vec<&str> = families
            .iter()
            .copied()
            .filter(|family| !spent.records.contains_key(*family))
            .collect();
        if !missing.is_empty() {
            let started = clock.now();
            let deadline = Deadline::after(clock, BUDGET.saturating_sub(spent.time));
            let read = read_in_parallel(missing.into_iter(), |family| {
                history.stats_by(family, areas, deadline)
            });
            spent.time += Duration::from_secs_f64(clock.now().seconds_since(started).max(0.0));
            for (family, mut reply) in read {
                score::use_product_catches(&mut reply, catches, areas);
                spent.records.insert(family, Arc::new(reply));
            }
        }
        families
            .into_iter()
            .filter_map(|family| spent.records.get_key_value(family))
            .map(|(family, reply)| (family.clone(), Arc::clone(reply)))
            .collect()
    }
}

#[cfg(test)]
#[path = "gate_history_tests.rs"]
mod tests;
