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
//! The named checks start beside the gate's own builds ([`Checks::run_beside_train`]),
//! and a family whose listing is slow holds up only its own checks ([`Checks::prove`]). On
//! December 23 the gate of train 33's repair ran one step after another: 5 minutes of lints and
//! `clippy`, then 16 minutes in which only the listing of `oracle` ran, then 20 minutes of builds
//! that needed nothing from that listing.
//!
//! The named checks are listed as a train lists them. An ordinary gate resolves `{stage}` in a
//! family's commands to another word than a train does, so its results had keys that no train
//! looks up.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};

use ignite_core::ids::{CheckName, TreeId};
use ignite_core::inputs::{self, Area, ChangedPaths};
use ignite_core::manifest::{Adapter, Family};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{IncompleteReason, RunStage, TrainGate};

use super::{Excused, GateRun, GateScope, drain};
use crate::checks::prepare::on_threads;
use crate::checks::time_lines::Stopwatch;
use crate::checks::{CheckRun, Checks, OpenTree, RunOptions, plan};
use crate::server::Context;

/// How many checks of one family an adaptation runs because they name a conflicted file as an
/// input. Thousands of checks can name one shared data file. The next train runs the others.
const COVERING_PER_FAMILY: usize = 200;

/// What the narrowed gate runs by name, and what it leaves to the train.
pub(in crate::checks) struct Narrowed {
    /// What the hub says the gate runs.
    terms: TrainGate,
    /// The tree and its families as a train opens them, which list the named checks.
    /// `None` when the tree cannot be opened, which running the checks after the gate reports.
    generation: Option<Box<(Checks, OpenTree)>>,
    named: BTreeSet<CheckName>,
    /// The recent product catches in the change's areas, one set of checks per close. The gate
    /// reports a check of each one it does not cover, and the next generation or train runs it.
    closes: Vec<BTreeSet<CheckName>>,
    left: Vec<String>,
    /// The families of the always set, whose checks the gate itself answers.
    own: BTreeSet<String>,
    /// The checks of `named` that run beside the gate's own, which the gate leaves out.
    beside: BTreeSet<CheckName>,
    /// Starts the checks of `beside`.
    begin: Option<Sender<()>>,
}

impl OpenTree {
    /// Starts the named checks of a narrowed gate, once the lints that build nothing have passed.
    /// A build that has started runs to its end, so starting it earlier would make a landing
    /// refused for its formatting wait for it.
    pub(in crate::checks) fn begin_named(&self) {
        if let Some(begin) = self.train.as_ref().and_then(|train| train.begin.as_ref()) {
            let _ = begin.send(());
        }
    }
}

impl Narrowed {
    /// Leaves to the train every check of `view` that is neither in the always set nor edited,
    /// and takes out those that run beside the gate.
    pub(in crate::checks) fn hold(&self, view: &mut plan::GateView) {
        view.recent_product_catches.clear();
        view.checks
            .retain(|check| !self.beside.contains(&check.check));
        for check in &mut view.checks {
            check.held = true;
            check.inputs_changed = false;
            check.digest_changed = false;
            check.rule_changed = false;
        }
    }
}

/// One of the two parts of a narrowed gate that run at once.
enum Part<'t, 's> {
    Gate(&'t mut OpenTree, Box<GateScope<'s>>),
    Named(Vec<CheckName>, Receiver<()>),
}

impl Checks {
    /// Starts the narrowed gate of `tree` when the landing ticket repairs a train or adapts a
    /// repair; `None` for any other ticket. The gate's own runner has resolved `{stage}` for a
    /// gate already, so the tree is opened here a second time, as a train opens it.
    pub(in crate::checks) fn begin_for_train(
        &self,
        ctx: &Context,
        tree: &TreeId,
        options: &RunOptions,
    ) -> Option<Narrowed> {
        let terms = train_gate(ctx, options)?;
        let generation = self.open_for(ctx, tree, RunStage::TipBefore).ok();
        Some(Narrowed {
            terms,
            generation: generation.map(Box::new),
            named: BTreeSet::new(),
            closes: Vec::new(),
            left: Vec::new(),
            own: BTreeSet::new(),
            beside: BTreeSet::new(),
            begin: None,
        })
    }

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
        let Some(mut narrowed) = tree.train.take() else {
            return among;
        };
        let index = ChangedPaths::new(changed);
        let scoped: BTreeSet<&str> = among.iter().map(|(name, _)| *name).collect();
        narrowed.closes = catches
            .closes
            .iter()
            .map(|close| {
                let in_scope = |check: &&CheckName| scoped.contains(check.family());
                close.iter().filter(in_scope).cloned().collect()
            })
            .filter(|close: &BTreeSet<CheckName>| !close.is_empty())
            .collect();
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
                narrowed.own.insert(name.to_owned());
                kept.push((name, family));
            } else if family.builds {
                narrowed
                    .named
                    .extend(listed().iter().map(|c| c.check.clone()));
            } else if listed().iter().any(|c| plan::edited(&c.check, &index)) {
                kept.push((name, family));
            } else {
                narrowed.left.push(name.to_owned());
            }
        }
        let covering = self.covering(ctx, tree, &narrowed.terms.conflicts);
        narrowed.named.extend(covering);
        // A failure with an open regression ticket of its own is not this ticket's to fix.
        narrowed.named.retain(|check| {
            let owner = catches.regressions.get(check);
            owner.is_none_or(|owner| Some(owner) == options.ticket.as_ref())
        });
        narrowed.named.extend(narrowed.terms.failed.iter().cloned());
        // The hub names every displaced catch of the train's landings, whatever its stage. The
        // next generation leaves these to the sweep, so the repair need not prove them.
        let witnesses = narrowed.terms.witnesses.iter();
        narrowed
            .named
            .extend(witnesses.filter(|check| !self.after_master(check)).cloned());
        tree.train = Some(narrowed);
        kept
    }

    /// Whether `family` runs what the workspace compiles, as a test does. A lint reads the source,
    /// and a build check's verdict is the build itself.
    fn runs_tests(&self, family: &Family) -> bool {
        !family.builds && (family.adapter == Adapter::Nextest || self.compiles(&family.needs))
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
                let own = listed
                    .package
                    .as_ref()
                    .is_some_and(|p| packages.contains(p))
                    || plan::edited(&listed.check, &index);
                if own {
                    covering.push(listed.check.clone());
                } else if readers < COVERING_PER_FAMILY
                    && listed.inputs.iter().any(|input| files.contains(input))
                {
                    readers += 1;
                    covering.push(listed.check.clone());
                }
            }
        }
        covering
    }

    /// Runs the gate of `scope` and, when it is narrowed, the named checks beside it, except
    /// those of the always set's families, which the gate answers. They start once the lints
    /// that build nothing have passed, and a later fault of the gate ends them. [`Checks::prove_for_train`] adds what they found.
    pub(super) fn run_beside_train(
        &self,
        ctx: &Context,
        tree: &mut OpenTree,
        options: &RunOptions,
        excused: &Excused,
        scope: GateScope<'_>,
    ) -> GateRun {
        // A repair and its adaptation run two sets of checks. The first fault
        // on either side ends outstanding build requests and starts one shared
        // limit for the commands still gathering diagnostics.
        let grace = tree.train_grace().cloned();
        let _builds = grace.as_ref().map(|g| g.watch_builds());
        let limited = grace.map(|g| drain::ending_when(ctx, Arc::new(move || g.over())));
        let ctx = limited.as_ref().unwrap_or(ctx);
        let mut names = Vec::new();
        let mut generation = None;
        let (begin, lints_passed) = channel();
        if let Some(narrowed) = &mut tree.train
            && let Some(opened) = narrowed.generation.take()
        {
            narrowed.beside = narrowed
                .named
                .iter()
                .filter(|c| !narrowed.own.contains(c.family()) && !excused.contains_key(*c))
                .cloned()
                .collect();
            names.extend(narrowed.beside.iter().cloned());
            generation = Some(opened);
            narrowed.begin = Some(begin);
        }
        let Some((checks, mut opened)) = generation.filter(|_| !names.is_empty()).map(|g| *g)
        else {
            return self.run_scoped_gate(ctx, tree, options, excused, scope);
        };
        // The family lists a name outside its stage's sample when the name is required.
        opened.signals.required.extend(names.iter().cloned());
        opened.pending = tree.pending.as_ref().map(drain::Pending::beside);
        let stop = Arc::new(AtomicBool::new(false));
        let parts = vec![
            Part::Gate(&mut *tree, Box::new(scope)),
            Part::Named(names, lints_passed),
        ];
        let mut ran = on_threads(parts, |part, own| match part {
            Part::Gate(tree, scope) => {
                let gated = self.run_scoped_gate(ctx, tree, options, excused, *scope);
                if !gated.run.passed() {
                    stop.store(true, Ordering::SeqCst);
                }
                tree.begin_named();
                Some((gated, Stopwatch::start(ctx)))
            }
            Part::Named(names, lints_passed) => {
                if lints_passed.recv().is_err() || stop.load(Ordering::SeqCst) {
                    return None;
                }
                *own = checks.prove(ctx, &opened, &names, options, &stop);
                None
            }
        });
        let found = ran.pop().map(|(_, found)| found);
        let (mut gated, waiting) = ran
            .pop()
            .and_then(|(gated, _)| gated)
            .expect("the gate's part returns what it ran");
        // Include the named verdicts before the gate validates inputs and
        // releases cached results. A cancelled listing cannot excuse a real
        // listing error that stopped the other side.
        if let Some(found) = found {
            if gated.run.passed() || opened.train_refused() {
                gated.run.absorb(without_unlisted(found));
            } else {
                gated.run.absorb(only_failures(found));
            }
        }
        gated.run.stage(ctx, "proving the repair", waiting);
        gated
    }

    /// Lists and runs `names` in the open `tree` as the next generation does, until `stop` is
    /// raised. A family that needs a compiled product to be listed is listed, built and run on a
    /// thread of its own, so the others do not wait for its listing. The families whose tests
    /// share one Cargo build stay together, so that one build serves them all.
    fn prove(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        names: &[CheckName],
        options: &RunOptions,
        stop: &Arc<AtomicBool>,
    ) -> CheckRun {
        let mut run = CheckRun::default();
        let mut groups: BTreeMap<&str, Vec<CheckName>> = BTreeMap::new();
        for name in names {
            let family = self.settings.manifest.families.get(name.family());
            let group = match family.map(|declared| &declared.family) {
                Some(family) if family.adapter == Adapter::Nextest => "tests",
                Some(family)
                    if self.compiles(family.list_needs.as_ref().unwrap_or(&family.needs)) =>
                {
                    name.family()
                }
                _ => "",
            };
            groups.entry(group).or_default().push(name.clone());
        }
        let ctx = drain::ending(ctx, stop);
        let ran = on_threads(groups.into_values().collect(), |names: Vec<_>, own| {
            self.run_named_in(&ctx, tree, &names, options, own, Some(stop));
        });
        for ((), own) in ran {
            run.absorb(own);
        }
        run
    }

    /// Whether any of `products` is compiled.
    fn compiles(&self, products: &[String]) -> bool {
        let declared = &self.settings.manifest.products;
        products.iter().any(|product| {
            declared
                .get(product)
                .is_some_and(ignite_core::manifest::Product::uses_build_slot)
        })
    }

    /// Adds to `gated` what the named checks of a narrowed gate found and what the gate left to
    /// the train, after running those that did not run beside the gate. Does nothing for any
    /// other gate.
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
        if crate::steps::stop_requested() || !gated.run.passed() {
            return;
        }
        let answered: BTreeSet<_> = gated.run.outcomes.iter().map(|(c, _)| c.clone()).collect();
        let names: Vec<CheckName> = narrowed
            .named
            .into_iter()
            .filter(|check| !answered.contains(check) && !narrowed.beside.contains(check))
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
        if !names.is_empty() && gated.run.passed() {
            let proving = Stopwatch::start(ctx);
            let run = self.run_listed_at(ctx, &tree.id, &names, options, RunStage::TipBefore);
            gated.run.absorb(without_unlisted(run));
            gated.run.stage(ctx, "proving the repair", proving);
            gated.seconds += proving.seconds(ctx);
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

/// `run` without the checks their families do not list. The change deleted such a check, or this
/// machine does not run it. The next generation lists the check itself, and drops it only when its
/// family's whole listing does.
fn without_unlisted(mut run: CheckRun) -> CheckRun {
    let gone: BTreeSet<CheckName> = run
        .failures
        .iter()
        .filter(|failure| failure.reason == Some(IncompleteReason::NotListed))
        .map(|failure| failure.check.clone())
        .collect();
    run.failures
        .retain(|failure| !gone.contains(&failure.check));
    run.outcomes.retain(|(check, _)| !gone.contains(check));
    run
}

/// The confirmed failures of `run`, which was ended early.
fn only_failures(run: CheckRun) -> CheckRun {
    let failed = |outcome: &Outcome| *outcome == Outcome::Fail;
    CheckRun {
        outcomes: run
            .outcomes
            .into_iter()
            .filter(|(_, outcome)| failed(outcome))
            .collect(),
        failures: run
            .failures
            .into_iter()
            .filter(|failure| failed(&failure.outcome))
            .collect(),
        failed_keys: run.failed_keys,
        ..CheckRun::default()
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
