//! Inputs and the hub's measured costs for check selection.
use super::{
    AreaRecord, BTreeMap, ChangedPaths, CheckName, CheckStats, CheckStatsReply, Cost, GateCheck,
    History, ProductCatch, Timestamp, UNKNOWN_COST, score,
};

/// A check's own file is one the change edits: its name, after the family, starts with that
/// path and goes on with `:` or `/` or ends there.
pub(crate) fn edited(check: &CheckName, changed: &ChangedPaths) -> bool {
    let name = check.as_str().split_once(':').map_or("", |(_, name)| name);
    changed.holds_prefix_of(name)
}

/// One of a check's own inputs, the path patterns its list line names, is a path the change
/// adds, edits or deletes. `changed` holds the deleted paths too, so a check that loses an
/// input runs as well.
pub(crate) fn own_inputs_changed(own: &[String], changed: &ChangedPaths) -> bool {
    own.iter().any(|pattern| changed.any_matches(pattern))
}

pub(super) fn cost(stats: &CheckStats) -> Option<Cost> {
    stats.median_cost.map(|median| {
        if &*stats.unit == "cpu_s" {
            Cost::CpuSeconds(median)
        } else {
            Cost::Billions(median)
        }
    })
}

/// A check's history, or `None` for a check that has never run.
pub(super) fn history(stats: &CheckStats) -> Option<History> {
    let median_cost = cost(stats)?;
    Some(History {
        areas: stats
            .areas
            .iter()
            .map(|a| {
                let record = AreaRecord {
                    runs: a.runs,
                    failures: a.failures,
                };
                (a.area.clone(), record)
            })
            .collect(),
        median_cost,
    })
}

/// The median of the family's checks' median costs, in billions of instructions.
pub(super) fn family_median_cost(reply: &CheckStatsReply) -> Cost {
    let mut costs: Vec<f64> = reply
        .checks
        .iter()
        .filter_map(cost)
        .map(|c| c.billions(score::BILLIONS_PER_CPU_SECOND))
        .collect();
    if costs.is_empty() {
        return UNKNOWN_COST;
    }
    costs.sort_by(f64::total_cmp);
    Cost::Billions(costs[costs.len() / 2])
}

pub(crate) fn rank(
    checks: &mut [GateCheck],
    manifest: &ignite_core::manifest::Manifest,
    catches: &[ProductCatch],
    now: Timestamp,
) {
    let counts = score::shares::catches(catches, now);
    let mut by_family = BTreeMap::<String, Vec<&mut GateCheck>>::new();
    for check in checks {
        by_family
            .entry(check.check.family().to_owned())
            .or_default()
            .push(check);
    }
    for (name, mut family) in by_family {
        if let Some(declared) = manifest.families.get(&name)
            && let Some(minutes) = declared.family.cpu_minutes
        {
            score::shares::rank(
                &mut family,
                minutes.seconds(),
                declared.family.list.is_none().then_some(0.),
                &counts,
                ignite_core::manifest::Severity::of(declared.family.severity),
            );
        }
    }
}
