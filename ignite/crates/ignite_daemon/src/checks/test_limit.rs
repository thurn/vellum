//! The limits on one `ignite test`, which `--all` lifts (see "Declaring a family" in
//! `docs/ignite.md`): a family's `test_limit`, the most of its checks, and its
//! `test_limit_cpu_minutes`, the most recorded CPU time of its checks without a cached result.
//!
//! Matching is by substring, so `ignite test client-interface:`, `'client-interface:*'` or a
//! bare `client-interface` select every check of the family. In the week to 2026-12-06 such
//! runs of the 3D client's roughly 112,000 interface checks cost 3,000 to 34,000 CPU-seconds
//! each and were over half of what agents spent on that family on one machine, often to learn
//! what the landing gate, which runs the checks a change affects within its budget, would have
//! told them. A count fits a family of Rust tests badly, where thousands take milliseconds and
//! a few take minutes, so it is limited by time instead.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex, PoisonError};

use ignite_core::ids::CheckName;
use ignite_core::protocol::Outcome;
use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::score::BILLIONS_PER_CPU_SECOND;
use ignite_core::time::Timestamp;

use super::plan::thousands;
use super::verbs::render;
use super::{Checks, OpenTree, Prepared, RunOptions};
use crate::server::Context;

/// The groups of checks a refusal by time names.
const COSTLIEST: usize = 3;

/// How long a family's recorded costs are kept. Reading the record of 17,680 Rust tests took
/// 6 seconds, which every `ignite test` of one would otherwise pay.
const KEPT_SECONDS: f64 = 60.0 * 60.0;

/// Each family's recorded CPU seconds by check, and when they were read.
pub(super) type Recorded = Mutex<HashMap<String, (Timestamp, Arc<HashMap<CheckName, f64>>)>>;

/// The refusal of a run whose names select more of some family than its limits allow, or
/// `None` when every family is within its limits or `all` asks for every selected check.
pub(super) fn refusal(
    checks: &Checks,
    ctx: &Context,
    tree: &OpenTree,
    prepared: &[Prepared],
    options: &RunOptions,
    all: bool,
) -> Option<Reply> {
    if all {
        return None;
    }
    let mut lines = Vec::new();
    for p in prepared {
        let Some((_, family)) = checks.families().find(|(name, _)| *name == p.family) else {
            continue;
        };
        let selected: Vec<&str> = p.keyed.iter().map(|k| k.listed.check.as_str()).collect();
        if let Some(limit) = family.test_limit
            && let Some(over) = over_limit(&p.family, limit, &selected)
        {
            lines.extend(over);
        } else if let Some(limit) = family.test_limit_cpu_minutes {
            lines.extend(over_time(checks, ctx, tree, p, options, limit).unwrap_or_default());
        }
    }
    (!lines.is_empty()).then(|| Reply::text(Exit::Usage, render(&lines)))
}

/// The refusal by time of one family's selected checks. A history that cannot be read refuses
/// nothing, and the cache is asked only when the records alone are over the limit.
fn over_time(
    checks: &Checks,
    ctx: &Context,
    tree: &OpenTree,
    prepared: &Prepared,
    options: &RunOptions,
    limit: u32,
) -> Option<Vec<(String, String)>> {
    if prepared.keyed.is_empty() {
        return None;
    }
    let costs = recorded_cpu_s(checks, ctx, &prepared.family)?;
    let cost = |check: &CheckName| costs.get(check).copied().unwrap_or(0.0);
    let limit_s = f64::from(limit) * 60.0;
    let recorded: f64 = prepared.keyed.iter().map(|k| cost(&k.listed.check)).sum();
    if recorded <= limit_s {
        return None;
    }
    let hits = checks.lookup_in_tree(ctx, tree, std::slice::from_ref(prepared), options);
    let uncached: Vec<(&str, f64)> = prepared
        .keyed
        .iter()
        .zip(hits)
        // Another machine's failure runs again here to be confirmed.
        .filter(|(_, hit)| {
            hit.as_ref()
                .is_none_or(|h| h.outcome == Outcome::Fail && h.machine != ctx.machine)
        })
        .map(|(k, _)| (k.listed.check.as_str(), cost(&k.listed.check)))
        .collect();
    over_minutes(&prepared.family, limit, &uncached)
}

/// Each recorded check of `family` with its median cost in CPU seconds.
fn recorded_cpu_s(
    checks: &Checks,
    ctx: &Context,
    family: &str,
) -> Option<Arc<HashMap<CheckName, f64>>> {
    let now = ctx.clock.now();
    let kept = &checks.recorded_costs;
    if let Some((at, costs)) = kept
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(family)
        && now < at.plus_seconds(KEPT_SECONDS)
    {
        return Some(costs.clone());
    }
    // One empty area asks for no per-area counts, which make a large family's record slow.
    let stats = checks.history.stats_in(family, &[String::new()]).ok()?;
    let costs: Arc<HashMap<CheckName, f64>> = Arc::new(
        stats
            .checks
            .into_iter()
            .filter_map(|check| {
                let cost = check.median_cost.filter(|c| c.is_finite() && *c > 0.0)?;
                let seconds = if &*check.unit == "instructions" {
                    cost / BILLIONS_PER_CPU_SECOND
                } else {
                    cost
                };
                Some((check.check, seconds))
            })
            .collect(),
    );
    kept.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(family.to_owned(), (now, costs.clone()));
    Some(costs)
}

/// The lines that refuse `uncached`, checks of `family` with their CPU seconds, when together
/// they are over `limit` minutes: the total, the costliest groups (a check's name up to its
/// last `::`), how to narrow the names, and how to run them all.
fn over_minutes(
    family: &str,
    limit: u32,
    uncached: &[(&str, f64)],
) -> Option<Vec<(String, String)>> {
    let total: f64 = uncached.iter().map(|(_, s)| s).sum();
    if total <= f64::from(limit) * 60.0 {
        return None;
    }
    let mut groups: BTreeMap<&str, f64> = BTreeMap::new();
    for &(check, seconds) in uncached {
        let group = check.rsplit_once("::").map_or(check, |(group, _)| group);
        *groups.entry(group).or_default() += seconds;
    }
    let mut groups: Vec<_> = groups.into_iter().collect();
    groups.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut lines = vec![(
        "refused".to_owned(),
        format!(
            "these names select uncached checks of {family} with {:.0} CPU minutes recorded, \
             over its test_limit_cpu_minutes of {limit}",
            total / 60.0
        ),
    )];
    lines.extend(groups.iter().take(COSTLIEST).map(|(group, seconds)| {
        (
            "costly".to_owned(),
            format!("{:.0} CPU minutes in {group}", seconds / 60.0),
        )
    }));
    lines.push((
        "narrow".to_owned(),
        format!(
            "name fewer: for one crate, `{family}:<crate>::*` and not `{family}:*<crate>*`, \
             which also matches every longer crate name (a crate's unit tests may be in a \
             package of their own); `ignite land` runs what the change affects"
        ),
    ));
    lines.push((
        "all".to_owned(),
        "`ignite test --all <names>` runs every check they select".to_owned(),
    ));
    Some(lines)
}

/// The lines that refuse `selected`, the checks of `family` some names matched, when there are
/// more than `limit` of them: how many, how to narrow the names, and how to run them all.
pub(crate) fn over_limit(
    family: &str,
    limit: usize,
    selected: &[&str],
) -> Option<Vec<(String, String)>> {
    if selected.len() <= limit {
        return None;
    }
    let example = selected.first().copied().unwrap_or(family);
    Some(vec![
        (
            "refused".to_owned(),
            format!(
                "these names select {} checks of {family}, over its test_limit of {}",
                thousands(selected.len()),
                thousands(limit),
            ),
        ),
        (
            "narrow".to_owned(),
            format!(
                "name fewer, by a longer part of a check's name such as `{example}`; \
                 `ignite check` runs the checks the change affects within the gate's budget"
            ),
        ),
        (
            "all".to_owned(),
            "`ignite test --all <names>` runs every check they select".to_owned(),
        ),
    ])
}

#[cfg(test)]
mod tests {
    use super::over_limit;

    #[test]
    fn a_run_within_the_limit_is_not_refused() {
        let selected = [
            "client-interface:a/you/1024x640",
            "client-interface:a/opponent/1024x640",
        ];
        assert_eq!(over_limit("client-interface", 2, &selected), None);
    }

    #[test]
    fn a_run_over_the_limit_is_refused_with_how_to_narrow_and_run_all() {
        let names: Vec<String> = (0..2_001)
            .map(|i| format!("client-interface:recording-{i}/you/1440x900"))
            .collect();
        let selected: Vec<&str> = names.iter().map(String::as_str).collect();
        let lines = over_limit("client-interface", 2_000, &selected).expect("refused");
        let text: Vec<String> = lines.iter().map(|(l, v)| format!("{l} {v}")).collect();
        assert_eq!(
            text,
            [
                "refused these names select 2,001 checks of client-interface, over its \
                 test_limit of 2,000",
                "narrow name fewer, by a longer part of a check's name such as \
                 `client-interface:recording-0/you/1440x900`; `ignite check` runs the checks \
                 the change affects within the gate's budget",
                "all `ignite test --all <names>` runs every check they select",
            ]
        );
    }
}
