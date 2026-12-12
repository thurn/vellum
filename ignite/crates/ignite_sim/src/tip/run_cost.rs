//! What one run of a check at the tip costs, from the CPU time its recorded runs took.
//!
//! The check book's median cost (`CheckRecord::cost`) is what Ignite's own decisions read: the
//! split before and after `master` moves, and the scores. It is not what a run costs. For the
//! test families it is many times more. In the snapshot of 2026-11-26 to 2026-12-10, the tip
//! runs that `check_days` records (2026-12-10) of `client-test` took 5,054 CPU seconds over
//! 10,230 runs, where the medians of the checks that ran add up to 4.1 million. The figures
//! for `rust` (CPU seconds) and `ignite` are 125 against 139,000 and 1,729 against 65,370. A
//! single check costs 0.2 s a run with a median of 548 s. Costed at their medians, one tip
//! round of those families took more than two simulated days on one machine, so `master`
//! never moved.
//!
//! Assumptions:
//!
//! - **A check's run** costs the mean CPU seconds of its runs in `check_days`, over every stage.
//! - **A check with no run there** costs its median times its family's ratio of recorded to
//!   median cost: the recorded CPU seconds of the family's runs in `check_days` over the sum of
//!   their checks' medians, one per run. A family with no run there keeps its medians.
//! - **Held-out days.** `check_days` begins on 2026-12-10, after `sim.fit_to` for the windows
//!   simulated so far, so these costs read days the validation holds out. They are the only
//!   record of what a run of one check costs. The ratio describes how a check's cost is counted,
//!   not how often anything happens, so a later window would not move it much.

use std::collections::BTreeMap;

use ignite_core::score::{BILLIONS_PER_CPU_SECOND, Cost};

use crate::snapshot::Snapshot;
use crate::state::State;

/// The recorded cost of a run of each check, and each family's ratio for the checks with none.
#[derive(Debug, Default)]
pub(super) struct RunCosts {
    /// Mean CPU seconds of a recorded run, by check.
    check: BTreeMap<String, f64>,
    /// Recorded CPU seconds over median CPU seconds, by family.
    ratio: BTreeMap<String, f64>,
}

impl RunCosts {
    pub(super) fn new(snapshot: &Snapshot) -> Self {
        let medians: BTreeMap<&str, (&str, f64)> = snapshot
            .checks
            .iter()
            .filter_map(|c| {
                let median = c.median_cost?;
                let cost = if c.unit == "instructions" {
                    Cost::Billions(median)
                } else {
                    Cost::CpuSeconds(median)
                };
                Some((c.name.as_str(), (c.family.as_str(), cpu_seconds(cost))))
            })
            .collect();
        let mut runs: BTreeMap<&str, (u64, f64)> = BTreeMap::new();
        for day in snapshot.check_days.iter().filter(|d| d.runs > 0) {
            let e = runs.entry(day.check_name.as_str()).or_default();
            e.0 += u64::from(day.runs);
            e.1 += day.cpu_s.max(0.0);
        }
        let mut sums: BTreeMap<&str, (f64, f64)> = BTreeMap::new();
        for (check, (n, cpu_s)) in &runs {
            if let Some((family, median)) = medians.get(check) {
                let e = sums.entry(family).or_default();
                e.0 += cpu_s;
                e.1 += *n as f64 * median;
            }
        }
        RunCosts {
            check: runs
                .into_iter()
                .map(|(check, (n, cpu_s))| (check.to_owned(), cpu_s / n as f64))
                .collect(),
            ratio: sums
                .into_iter()
                .filter(|(_, (_, median))| *median > 0.0)
                .map(|(family, (recorded, median))| (family.to_owned(), recorded / median))
                .collect(),
        }
    }

    /// One run's CPU seconds on a machine of speed 1.0, under `checks.replace`.
    pub(super) fn cost(&self, state: &State, check: &str) -> f64 {
        let Some(record) = state.checks.get(check) else {
            return 0.0;
        };
        let base = self.check.get(check).copied().unwrap_or_else(|| {
            cpu_seconds(record.cost) * self.ratio.get(&record.family).copied().unwrap_or(1.0)
        });
        base * state.scenario.checks.cost_share(&record.family)
    }
}

/// A cost in CPU seconds.
pub(super) fn cpu_seconds(cost: Cost) -> f64 {
    cost.billions(BILLIONS_PER_CPU_SECOND) / BILLIONS_PER_CPU_SECOND
}
