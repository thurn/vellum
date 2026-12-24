//! Runs a fixed sample of a family's checks in the gate of a change to the rules they judge by.
//!
//! A family with `rule_inputs` applies the same rules to thousands of recorded cases, and its
//! list lines mark a sample of them with `rule_sample`. A change to a rule can fail a case that
//! has always passed, and a check that has always passed scores too low for the gate to choose it.
//! So when a change edits a rule, its first gate runs the whole sample, outside the budget.
//!
//! Only code counts: a change to comments or `#[cfg(test)]` items leaves every verdict as it was.
//! A change is remembered with the rules its sample passed under, so a later gate of it runs the
//! sample again only when the rules themselves differ. That keeps the sample out of a landing's
//! turn on the staging lease. What other landings change meanwhile in what the cases show is left
//! to tip verification, as it is for a check forced by its digest (see `digest_gate`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use ignite_core::gate::{GatePlan, Why};
use ignite_core::ids::{CheckName, TicketId};
use ignite_core::manifest::{Family, Kind};
use ignite_core::protocol::Outcome;
use ignite_core::rust_source;

use super::scope::GateChanges;
use super::spent::GateMemory;
use super::{CheckRun, Checks, OpenTree, RunOptions, digest_gate};
use crate::server::Context;

/// The checks of one family's rule sample that a gate planned, and the rules they judge by.
struct RuleSample {
    family: String,
    rules: String,
    checks: BTreeSet<CheckName>,
}

/// What a change forced into its gate, which the change remembers once it passes.
pub(super) struct Forced {
    /// The change's own files.
    changed: Vec<String>,
    /// The checks forced by their digests, each with its digest.
    digests: BTreeMap<CheckName, String>,
    samples: Vec<RuleSample>,
}

impl Forced {
    pub(super) fn new(
        changes: &GateChanges<'_>,
        digests: BTreeMap<CheckName, String>,
        plan: &GatePlan,
    ) -> Self {
        Self {
            changed: changes.paths.to_vec(),
            digests,
            samples: planned(&changes.rules, plan),
        }
    }
}

impl Checks {
    /// Remembers what of `forced` passed in `run`, so a later gate of the same change does not
    /// force it again.
    pub(super) fn remember_forced(
        &self,
        ctx: &Context,
        options: &RunOptions,
        forced: &Forced,
        run: &CheckRun,
    ) {
        self.remember_digest_passes(ctx, options, &forced.changed, &forced.digests, run);
        self.remember_rule_passes(ctx, options, &forced.changed, &forced.samples, run);
    }

    /// Each regression family whose rules `changed` edits, with the hash of the rules in `tree`.
    /// A family whose sample already passed under those rules in an earlier gate of the same
    /// change is left out.
    pub(super) fn changed_rules(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        changed: &[String],
        ticket: Option<&TicketId>,
    ) -> BTreeMap<String, String> {
        let touched: Vec<(&str, &Family, Vec<&String>)> = self
            .families()
            .filter(|(_, family)| family.kind == Kind::Regression)
            .filter_map(|(name, family)| {
                let paths: Vec<_> = changed.iter().filter(|p| family.holds_rules(p)).collect();
                (!paths.is_empty()).then_some((name, family, paths))
            })
            .collect();
        if touched.is_empty() {
            return BTreeMap::new();
        }
        let base = digest_gate::base_commit(self, ctx, tree);
        let passed = GateMemory(&self.cache.conn()).digest_passed(ticket, changed);
        let here = |path: &str| fs::read_to_string(tree.path.join(path)).unwrap_or_default();
        touched
            .into_iter()
            .filter(|(_, _, paths)| {
                // A file that cannot be read at the base counts as empty there, so its rules
                // count as changed.
                paths.iter().any(|path| {
                    let before = base
                        .as_ref()
                        .and_then(|base| ctx.git.read_file(base, path).ok().flatten())
                        .unwrap_or_default();
                    code(path, &before) != code(path, &here(path))
                })
            })
            .map(|(name, family, _)| {
                let rules: Vec<_> = tree
                    .tracked
                    .iter()
                    .map(String::as_str)
                    .chain(changed.iter().map(String::as_str))
                    .filter(|path| family.holds_rules(path))
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .map(|path| {
                        let code = code(path, &here(path));
                        (path.to_owned(), rust_source::code_id(&code))
                    })
                    .collect();
                (name.to_owned(), Self::sources_hash(&rules).to_string())
            })
            .filter(|(name, rules)| marker(name).is_none_or(|m| passed.get(&m) != Some(rules)))
            .collect()
    }

    /// Remembers each sample of `samples` whose every check passed in `run`.
    fn remember_rule_passes(
        &self,
        ctx: &Context,
        options: &RunOptions,
        changed: &[String],
        samples: &[RuleSample],
        run: &CheckRun,
    ) {
        let clean: BTreeSet<&CheckName> = run
            .outcomes
            .iter()
            .filter(|(_, outcome)| matches!(outcome, Outcome::Pass | Outcome::Flaky))
            .map(|(check, _)| check)
            .collect();
        let passed: BTreeMap<CheckName, String> = samples
            .iter()
            .filter(|sample| sample.checks.iter().all(|check| clean.contains(check)))
            .filter_map(|sample| Some((marker(&sample.family)?, sample.rules.clone())))
            .collect();
        if !passed.is_empty() {
            GateMemory(&self.cache.conn()).passed_digests(
                ctx.clock.now(),
                options.ticket.as_ref(),
                changed,
                &passed,
                &BTreeSet::new(),
            );
        }
    }
}

/// The sample of each family in `rules` that `plan` runs or answers from the cache.
fn planned(rules: &BTreeMap<String, String>, plan: &GatePlan) -> Vec<RuleSample> {
    rules
        .iter()
        .map(|(family, rules)| RuleSample {
            family: family.clone(),
            rules: rules.clone(),
            checks: plan
                .run
                .iter()
                .chain(&plan.cached)
                .filter(|p| p.why == Why::RuleChanged && p.check.family() == family)
                .map(|p| p.check.clone())
                .collect(),
        })
        .filter(|sample| !sample.checks.is_empty())
        .collect()
}

/// The name under which a change's memory of passed digests keeps the rules `family`'s sample
/// passed under. No listed check has it.
fn marker(family: &str) -> Option<CheckName> {
    CheckName::new(format!("{family}:rule-sample")).ok()
}

/// What of a rule file can change a verdict: a Rust file's code without comments and
/// `#[cfg(test)]` items, and any other file whole.
fn code(path: &str, text: &str) -> String {
    let rust = std::path::Path::new(path)
        .extension()
        .is_some_and(|e| e == "rs");
    rust.then(|| rust_source::production_code(text))
        .flatten()
        .unwrap_or_else(|| text.to_owned())
}
