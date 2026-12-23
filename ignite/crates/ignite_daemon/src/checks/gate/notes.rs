//! The lines of a gate's output about whole families: the `budget` warning for families that
//! spent past their family budget, and the `deferred`, `known` and `carried` lines.

use std::collections::BTreeMap;

use ignite_core::family_budget::{self, Overrun, Place, Spent};

use super::{GateBudget, GateRun, billions_text, part_text};
use crate::checks::{CheckRun, Checks};

impl Checks {
    /// The families in `spent` that passed a limit of their manifest's `budget` that applies at
    /// `place`.
    pub(crate) fn over_budget(
        &self,
        spent: &BTreeMap<String, Spent>,
        place: Place,
    ) -> Vec<Overrun> {
        let budgets = self
            .families()
            .filter_map(|(name, family)| Some((name, family.budget.as_ref()?)));
        family_budget::overruns(budgets, spent, place)
    }
}

/// The `budget` warning line: the families whose check commands spent past their family budget
/// in this gate, with what they spent. It never refuses the landing.
pub(super) fn over_budget_line(gated: &GateRun) -> Option<(String, String)> {
    family_budget::warning(&gated.over_budget).map(|text| ("budget".to_owned(), text))
}

/// The `deferred` line: the families this machine does not run that tip verification runs.
pub(super) fn deferred_line(gated: &GateRun) -> Option<(String, String)> {
    let n = gated.deferred.len();
    let families = if n == 1 { "family" } else { "families" };
    (n > 0).then(|| {
        (
            "deferred".to_owned(),
            format!(
                "{n} {families} this machine does not run, left to tip verification: {}",
                gated.deferred.join(", ")
            ),
        )
    })
}

/// The `scope` lines: how many families the gate left out before listing them, and how many
/// checks after, because the change touches none of their inputs.
pub(in crate::checks) fn scope_lines(run: &CheckRun) -> Vec<(String, String)> {
    let left_out = |n: usize, one: &str, many: &str, when: &str| {
        let what = if n == 1 { one } else { many };
        (n > 0).then(|| {
            (
                "scope".to_owned(),
                format!(
                    "{} {what} left out{when}: the change touches none of their inputs",
                    super::plan::thousands(n)
                ),
            )
        })
    };
    left_out(run.out_of_scope.len(), "family", "families", "")
        .into_iter()
        .chain(left_out(
            run.unaffected.len(),
            "check",
            "checks",
            " after listing",
        ))
        .collect()
}

/// The `unmeasured` line: the families whose listing could not measure this machine, which
/// tip verification runs on the machines that can (see `unmeasured.rs`).
pub(super) fn unmeasured_line(gated: &GateRun) -> Option<(String, String)> {
    let names = &gated.run.unmeasured;
    let families = if names.len() == 1 {
        "family"
    } else {
        "families"
    };
    (!names.is_empty()).then(|| {
        (
            "unmeasured".to_owned(),
            format!(
                "{} {families} this machine cannot measure, left to tip verification: {}",
                names.len(),
                names.join(", ")
            ),
        )
    })
}

/// The `known` line: the checks left out because they already fail without the change, with their
/// regression tickets.
pub(super) fn known_line(gated: &GateRun) -> Option<(String, String)> {
    let n = gated.known_failing.len();
    let checks = if n == 1 { "check" } else { "checks" };
    (n > 0).then(|| {
        let named: Vec<String> = gated
            .known_failing
            .iter()
            .map(|(check, ticket)| format!("{check} ({ticket})"))
            .collect();
        (
            "known".to_owned(),
            format!(
                "{n} {checks} left out as known-failing: they fail without this change too: {}",
                named.join(", ")
            ),
        )
    })
}

/// The `carried` line: the families an earlier pass of the landing judged, which this pass
/// did not judge again because the commits landed since touch none of their inputs.
pub(super) fn carried_line(gated: &GateRun) -> Option<(String, String)> {
    let n = gated.carried.len();
    let families = if n == 1 { "family" } else { "families" };
    (n > 0).then(|| {
        (
            "carried".to_owned(),
            format!(
                "{n} {families} from the earlier pass: the commits landed since touch none of \
                 their inputs"
            ),
        )
    })
}

/// The `budget` line: the budget, the rate it converted at, and what was spent within it,
/// including what an earlier gate of the change spent on checks now cached.
pub(super) fn budget_line(budget: &GateBudget) -> (String, String) {
    let paid = if budget.paid > 0.0 {
        format!(
            ", {} billion spent by an earlier gate of this change",
            billions_text(budget.paid)
        )
    } else {
        String::new()
    };
    (
        "budget".to_owned(),
        format!(
            "{:.0} s at {:.1} billion/s = {} billion: {} within it, {} outside it, {} \
             cached{paid}",
            budget.seconds,
            budget.rate,
            billions_text(budget.billions()),
            part_text(budget.scored),
            part_text(budget.forced),
            part_text(budget.cached),
        ),
    )
}

/// The `tip` line: what the gate left to tip verification, and why.
pub(super) fn tip_line(gated: &GateRun) -> Option<(String, String)> {
    let run = &gated.run;
    let cold_families: Vec<&str> = (run.cold_families.iter())
        .filter(|name| !run.left_whole.contains(name))
        .map(String::as_str)
        .collect();
    let families = cold_families.len();
    if gated.left == 0 && families == 0 {
        return None;
    }
    let mut parts = Vec::new();
    let cold = if gated.price_lines.is_empty() {
        "a product this tree has never built"
    } else {
        "a product without a matching input fingerprint"
    };
    if let Some(budget) = &gated.budget {
        let missing = format!("needing {cold}");
        for (part, why) in [
            (budget.past_budget, "past the budget"),
            (budget.cold, missing.as_str()),
            (budget.below, "below the threshold"),
            (budget.held, "kept out of the gate by their family's stage"),
        ] {
            if part.0 > 0 {
                parts.push(format!("{} {why}", part_text(part)));
            }
        }
    }
    if families > 0 {
        let word = if families == 1 { "family" } else { "families" };
        parts.push(format!(
            "{families} {word} not listed, as listing needs {cold} ({})",
            cold_families.join(", ")
        ));
    }
    Some((
        "tip".to_owned(),
        format!(
            "{} checks left to tip verification: {}",
            super::plan::thousands(gated.left),
            parts.join("; ")
        ),
    ))
}
