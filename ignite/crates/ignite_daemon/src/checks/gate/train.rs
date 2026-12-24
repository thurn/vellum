//! The landing gate of a ticket that repairs a release train, or that adapts such a repair to
//! staging after the two conflicted (see "Release trains" in `docs/ignite.md`).
//!
//! The train's next generation verifies the commit of a repair, and the next train verifies an
//! adaptation, so this gate leaves to them whatever they would run anyway. It runs:
//!
//! - the builds and lints in the always set, and the checks whose own file the change edits
//!   ([`Checks::narrow_for_train`]);
//! - by name, after those pass: the checks the ticket must fix, the displaced catches, the
//!   protected checks and other builds that the next generation forces, and, for an adaptation,
//!   the checks that cover the files that conflicted ([`Checks::prove_for_train`]).
//!
//! On December 23 the gate of train 31's repair ran every client test, because the client's test
//! families are in the always set, and the gate of its adaptation ran them again. Neither ran the
//! checks that had failed on the train: seven of them had no result at the repaired commit, so
//! the next generation ran them.
//!
//! A displaced catch whose family runs after `master` moves is not among them, because no
//! generation runs it. On December 23 the repair of train 33 spent 35 minutes on one.
//!
//! The named checks are listed as a train lists them. An ordinary gate resolves `{stage}` in a
//! family's commands to another word than a train does, so its results had keys that no train
//! looks up.

use std::collections::BTreeSet;

use ignite_core::ids::CheckName;
use ignite_core::inputs::{self, Area, ChangedPaths};
use ignite_core::manifest::{Adapter, Family};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{IncompleteReason, RunStage, TrainGate};

use super::{Excused, GateRun};
use crate::checks::time_lines::Stopwatch;
use crate::checks::{Checks, OpenTree, RunOptions, plan};
use crate::server::Context;

/// How many checks of one family an adaptation runs because they name a conflicted file as an
/// input. Thousands of checks can name one shared data file. The next train runs the others.
const COVERING_PER_FAMILY: usize = 200;

/// What the narrowed gate runs by name, and what it leaves to the train.
#[derive(Default)]
pub(in crate::checks) struct Narrowed {
    named: BTreeSet<CheckName>,
    /// The recent product catches in the change's areas, one set of checks per close. The gate
    /// reports a check of each one it does not cover, and the next generation or train runs it.
    closes: Vec<BTreeSet<CheckName>>,
    left: Vec<String>,
}

/// Leaves to the train every check of `view` that is neither in the always set nor edited.
pub(in crate::checks) fn hold(view: &mut plan::GateView) {
    view.recent_product_catches.clear();
    for check in &mut view.checks {
        check.held = true;
        check.inputs_changed = false;
        check.digest_changed = false;
    }
}

impl Checks {
    /// The families of `among` that the gate still judges in full. For any ticket but a train
    /// repair or its adaptation, all of them.
    pub(super) fn narrow_for_train<'a>(
        &self,
        ctx: &Context,
        tree: &mut OpenTree,
        changed: &[String],
        catches: &plan::GateCatches,
        options: &RunOptions,
        among: Vec<(&'a str, &'a Family)>,
    ) -> Vec<(&'a str, &'a Family)> {
        let Some(terms) = train_gate(ctx, options) else {
            return among;
        };
        let index = ChangedPaths::new(changed);
        let scoped: BTreeSet<&str> = among.iter().map(|(name, _)| *name).collect();
        let mut narrowed = Narrowed {
            closes: catches
                .closes
                .iter()
                .map(|close| {
                    let in_scope = |check: &&CheckName| scoped.contains(check.family());
                    close.iter().filter(in_scope).cloned().collect()
                })
                .filter(|close: &BTreeSet<CheckName>| !close.is_empty())
                .collect(),
            ..Narrowed::default()
        };
        let protected = ctx.config.rules.protected.iter();
        narrowed.named.extend(
            protected
                .filter_map(|entry| entry.parse::<CheckName>().ok())
                .filter(|check| scoped.contains(check.family())),
        );
        let mut kept = Vec::new();
        for (name, family) in among {
            let listed = || self.latest_listing(name).map_or(Vec::new(), |k| k.checks);
            if family.always_for(changed) && !self.runs_tests(family) {
                kept.push((name, family));
            } else if family.builds {
                narrowed.named.extend(listed().into_iter().map(|c| c.check));
            } else if listed().iter().any(|c| plan::edited(&c.check, &index)) {
                kept.push((name, family));
            } else {
                narrowed.left.push(name.to_owned());
            }
        }
        narrowed
            .named
            .extend(self.covering(ctx, tree, &terms.conflicts));
        // A failure with an open regression ticket of its own is not this ticket's to fix.
        narrowed.named.retain(|check| {
            let owner = catches.regressions.get(check);
            owner.is_none_or(|owner| Some(owner) == options.ticket.as_ref())
        });
        narrowed.named.extend(terms.failed);
        // The hub names every displaced catch of the train's landings, whatever its stage. The
        // next generation leaves these to the sweep, so the repair need not prove them.
        let witnesses = terms.witnesses.into_iter();
        narrowed
            .named
            .extend(witnesses.filter(|check| !self.after_master(check)));
        tree.train = Some(narrowed);
        kept
    }

    /// Whether `family` runs what the workspace compiles, as a test does. A lint reads the source,
    /// and a build check's verdict is the build itself.
    fn runs_tests(&self, family: &Family) -> bool {
        let products = &self.settings.manifest.products;
        !family.builds
            && (family.adapter == Adapter::Nextest
                || family.needs.iter().any(|need| {
                    products
                        .get(need)
                        .is_some_and(ignite_core::manifest::Product::uses_build_slot)
                }))
    }

    /// The checks that cover `files`, from each family's newest listing: the tests of the packages
    /// that hold them, the checks named after them, and the checks that name one as their input.
    fn covering(&self, ctx: &Context, tree: &OpenTree, files: &[String]) -> Vec<CheckName> {
        if files.is_empty() {
            return Vec::new();
        }
        let index = ChangedPaths::new(files);
        let packages: BTreeSet<String> = files
            .iter()
            .filter_map(|file| match inputs::area(file, &tree.graph) {
                Area::Package(name) => Some(name),
                Area::Directory(_) => None,
            })
            .collect();
        let mut covering = Vec::new();
        for (name, family) in self.families() {
            if family.kind != ignite_core::manifest::Kind::Regression
                || family.scheduled(&ctx.config)
                || !family.gate_admits(files)
            {
                continue;
            }
            let checks = self.latest_listing(name).map_or(Vec::new(), |k| k.checks);
            let mut readers = 0;
            for listed in checks {
                let own = listed.package.is_some_and(|p| packages.contains(&p))
                    || plan::edited(&listed.check, &index);
                if own {
                    covering.push(listed.check);
                } else if readers < COVERING_PER_FAMILY
                    && listed.inputs.iter().any(|input| files.contains(input))
                {
                    readers += 1;
                    covering.push(listed.check);
                }
            }
        }
        covering
    }

    /// Runs the named checks of a narrowed gate that passed so far, and adds what they found and
    /// what the gate left to the train to `gated`. Does nothing for any other gate.
    pub(in crate::checks) fn prove_for_train(
        &self,
        ctx: &Context,
        tree: &mut OpenTree,
        options: &RunOptions,
        excused: &Excused,
        gated: &mut GateRun,
    ) {
        let Some(narrowed) = tree.train.take() else {
            return;
        };
        if !gated.run.passed() || crate::steps::stop_requested() {
            return;
        }
        let answered: BTreeSet<_> = gated.run.outcomes.iter().map(|(c, _)| c.clone()).collect();
        let names: Vec<CheckName> = narrowed
            .named
            .into_iter()
            .filter(|check| !answered.contains(check))
            .filter(|check| match excused.get(check) {
                Some(ticket) => {
                    let known = (check.clone(), ticket.clone());
                    if !gated.known_failing.contains(&known) {
                        gated.known_failing.push(known);
                    }
                    false
                }
                None => true,
            })
            .collect();
        if !names.is_empty() {
            let proving = Stopwatch::start(ctx);
            let mut run = self.run_listed_at(ctx, &tree.id, &names, options, RunStage::TipBefore);
            // The change deleted the check, or this machine does not run it. The next generation
            // lists the check itself, and drops it only when its family's whole listing does.
            let unlisted = |reason| reason == Some(IncompleteReason::NotListed);
            let gone: BTreeSet<CheckName> = run
                .failures
                .iter()
                .filter(|failure| unlisted(failure.reason))
                .map(|failure| failure.check.clone())
                .collect();
            run.failures
                .retain(|failure| !gone.contains(&failure.check));
            run.outcomes.retain(|(check, _)| !gone.contains(check));
            gated.run.absorb(run);
            gated.run.stage(ctx, "proving the repair", proving);
        }
        let passed: BTreeSet<&CheckName> = gated
            .run
            .outcomes
            .iter()
            .filter(|(_, outcome)| *outcome == Outcome::Pass)
            .map(|(check, _)| check)
            .collect();
        let displaced = narrowed
            .closes
            .iter()
            .filter(|close| !close.iter().any(|check| passed.contains(check)))
            .filter_map(|close| close.first().cloned());
        gated.displaced_catches.extend(displaced);
        gated.displaced_catches.sort();
        gated.displaced_catches.dedup();
        if !narrowed.left.is_empty() {
            gated.price_lines.push((
                "train".to_owned(),
                format!(
                    "left to the next generation or train: {}",
                    narrowed.left.join(", ")
                ),
            ));
        }
    }
}

/// What the hub says the gate of the landing ticket runs, or `None` for the ordinary gate, also
/// when the hub cannot say.
fn train_gate(ctx: &Context, options: &RunOptions) -> Option<TrainGate> {
    ctx.config.effective_train()?;
    ctx.hub
        .train_gate(options.ticket.as_ref()?)
        .unwrap_or_else(|error| {
            eprintln!("ignite: the ordinary gate runs, as the hub gave no train gate: {error}");
            None
        })
}
