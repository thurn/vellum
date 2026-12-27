//! The landing gate selects checks affected by the change and reuses exact cache hits.
//!
//! Opted-in gates charge builds, listings and retries and retain displaced witnesses.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead as _, Read as _};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use ignite_core::budget::billions_text;
use ignite_core::family_budget::Place;
use ignite_core::gate::{GatePlan, cost_of};
use ignite_core::ids::{CheckName, TicketId, TreeId};
use ignite_core::manifest::Family;
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::CachedResult;

use grace::Grace;
use notes::{
    budget_line, carried_line, deferred_line, known_line, over_budget_line, unmeasured_line,
};

use super::landing_view::landing_view;
use super::plan;
use super::rule_sample::Forced;
use super::scope::GateChanges;
use super::time_lines::{Stopwatch, listed_line, slow_line, took_line};
use super::verbs::{counts, failure_lines, gate_view_of, unbuilt, worktree_changes};
use super::{
    CheckRun, Checks, GatePreparation, Keyed, OpenTree, Prepared, RunOptions, UnfiledRegression,
};
use crate::server::Context;

mod carried;
pub(super) mod drain;
mod economic_shadow;
pub(super) mod grace;
mod incomplete;
pub(super) mod notes;
pub(super) mod pricing;
mod scope_packages;
pub(super) mod train;

/// A check the gate chose, with its cached result when the plan takes it from the cache.
pub(super) type Item = (Keyed, Option<CachedResult>);

struct GateScope<'a> {
    run: CheckRun,
    among: Vec<(&'a str, &'a Family)>,
    changes: GateChanges<'a>,
    catches: plan::GateCatches,
    scoped: Vec<String>,
    carried: Vec<String>,
}

/// What the landing gate ran: the checks it chose, and how many it left to tip verification.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GateRun {
    pub run: CheckRun,
    /// One witness per recent product fix that could not run before landing.
    pub displaced_catches: Vec<CheckName>,
    pub deferred_builds: Vec<String>,
    pub price_lines: Vec<(String, String)>,
    /// Checks past the budget, needing a product the tree has never built, or below the
    /// threshold, which tip verification runs.
    pub left: usize,
    /// How many of [`GateRun::left`] each family has, for the families with any. A family in
    /// `run.cold_families` is not here: it was never listed, so its checks are not counted.
    pub left_by_family: BTreeMap<String, usize>,
    /// How the gate spent its budget; `None` when it stopped before choosing.
    pub budget: Option<GateBudget>,
    /// The families the change can affect, which the gate judged (see [`Checks::scope`]),
    /// including those it carried over from an earlier pass.
    pub scoped: Vec<String>,
    /// The families an earlier passing gate of the same landing judged, and that the commits
    /// landed since touch none of the inputs of, so they were not judged again (see
    /// [`Carried`]).
    pub carried: Vec<String>,
    /// The families the gate judged to the end: every check it planned for them passed. A gate
    /// that failed or was cut short names here what a later gate need not judge again.
    pub finished: BTreeSet<String>,
    /// Checks the gate left out because they already fail at the tip, each with its regression
    /// ticket: those the hub has an open regression ticket for, and those the landing found
    /// failing at the tip it was rebased onto (see [`Excused`]).
    pub known_failing: Vec<(CheckName, TicketId)>,
    /// The families the change may affect that this machine's `families` list leaves out, which
    /// tip verification runs on the machines that run them (see `deferred.rs`).
    pub deferred: Vec<String>,
    /// What comparing the gate's failures with the tip the landing was rebased onto found, when
    /// they still refuse the landing.
    pub base: Option<String>,
    /// Checks whose staging failures still need verification or filing.
    pub unfiled_regressions: BTreeMap<CheckName, UnfiledRegression>,
    /// Failing checks that passed at the base. A mixed verdict tells the worker to fix these
    /// before retrying the regression filings.
    pub passes_at_base: Vec<CheckName>,
    /// The checks of `passes_at_base` passed on `staging` earlier, and the landing was refused
    /// without running them there (see `crate::land::evidence`).
    pub not_compared: bool,
    /// Failing checks that a cloud landing found failing at the tip in its container as well,
    /// and that a fleet machine passed at that tip (`UnfiledRegression::Passed`). The failure
    /// belongs to the container, so it is not the change's, but no run in the container can
    /// tell whether the change also breaks the check. The landing is refused with the advice to
    /// release the ticket to the fleet (see `crate::land::replies`).
    pub fleet_only: Vec<CheckName>,
    /// The gate hit incomplete checks or incomplete families at a base older than the tip. A
    /// landing by verdict then
    /// rebases onto the tip and gates there, where a check fixed at the tip passes and a check
    /// failing at the tip too is filed as a regression and left out. Telling the worker to sync
    /// instead looped when `ignite sync` rebased onto an older commit than the tip: the worker
    /// released the ticket and the pool gave it to another worker, which redid the work.
    pub fails_at_older_base: bool,
    /// The seconds the gate took, from opening the tree to its last check, which the `took`
    /// line splits into the stages recorded in `run.stages`.
    pub seconds: f64,
    /// The families whose check commands spent past their family budget in this gate, which
    /// the `budget` warning line names. Reported only: it never refuses the landing.
    pub over_budget: Vec<ignite_core::family_budget::Overrun>,
}

/// Checks a landing found failing at the tip it was rebased onto as well as in its own commit,
/// each with the regression ticket the hub filed or joined for it. The gate leaves them out as
/// known to fail, as it does a check with an open regression ticket.
pub type Excused = BTreeMap<CheckName, TicketId>;

pub use carried::Carried;

/// How the gate spent its budget, in billions of instructions from each check's recorded cost.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GateBudget {
    /// `[gate] seconds`.
    pub seconds: f64,
    /// Billions of instructions per second of wall time that seconds converted at.
    pub rate: f64,
    /// Chosen by score and run, with the start-ups of the families they start.
    pub scored: (usize, f64),
    /// Run whatever the budget, with the start-ups of their families.
    pub forced: (usize, f64),
    /// Answered from the cache, with what running them would have cost.
    pub cached: (usize, f64),
    /// Billions of the budget an earlier gate of the same change spent on checks this
    /// gate answered from the cache (see `ignite_core::gate`).
    pub paid: f64,
    /// Left to tip verification because the budget was spent.
    pub past_budget: (usize, f64),
    /// Left to tip verification because they need a product the tree has never built.
    pub cold: (usize, f64),
    /// Left to tip verification because their score is below the threshold.
    pub below: (usize, f64),
    /// Left to tip verification because their family's `stage` keeps them out of the gate.
    pub held: (usize, f64),
    /// The products the tree had never built when the gate started.
    pub unbuilt: BTreeSet<String>,
}

impl GateBudget {
    /// The budget in billions of instructions.
    pub fn billions(&self) -> f64 {
        self.seconds * self.rate
    }
}

impl Checks {
    /// Runs what the landing gate runs on `tree` as it is: the always set and the checks whose
    /// score passes the threshold, within the cap, each from the cache where it can be.
    pub fn gate(&self, ctx: &Context, tree: &TreeId, options: &RunOptions) -> GateRun {
        self.gate_carrying(ctx, tree, options, None, &Excused::new())
    }

    /// [`Checks::gate`], judging again only the families `carried` does not carry over, and
    /// leaving out the checks in `excused` as known to fail.
    pub fn gate_carrying(
        &self,
        ctx: &Context,
        tree: &TreeId,
        options: &RunOptions,
        carried: Option<&Carried>,
        excused: &Excused,
    ) -> GateRun {
        self.gate_carrying_with_history(ctx, tree, options, carried, excused, &Arc::default())
    }

    /// [`Checks::gate_carrying`], sharing check history across passes of one landing and
    /// offering a build seed once the scope of this pass is known.
    pub fn gate_carrying_with_history<'a>(
        &self,
        ctx: &Context,
        tree: &TreeId,
        options: &RunOptions,
        carried: Option<&Carried>,
        excused: &Excused,
        preparation: impl Into<GatePreparation<'a>>,
    ) -> GateRun {
        let preparation = preparation.into();
        let opening = Stopwatch::start(ctx);
        match self.open_for(ctx, tree, super::RunStage::Gate) {
            Ok((checks, mut tree)) => {
                tree.train = self.begin_for_train(ctx, &tree.id, options);
                tree.share_history(preparation.history);
                let mut gated =
                    checks.gate_in(ctx, &mut tree, options, carried, excused, preparation);
                self.prove_for_train(ctx, &mut tree, options, excused, &mut gated);
                gated.opened(ctx, opening);
                gated
            }
            Err(error) => {
                let mut gated = GateRun::default();
                gated
                    .run
                    .incomplete_families
                    .push((format!("tree {tree}: {error}"), std::path::PathBuf::new()));
                gated
            }
        }
    }

    pub(super) fn gate_in(
        &self,
        ctx: &Context,
        tree: &mut OpenTree,
        options: &RunOptions,
        carried: Option<&Carried>,
        excused: &Excused,
        preparation: GatePreparation<'_>,
    ) -> GateRun {
        let started = Stopwatch::start(ctx);
        let _covered = crate::steps::uncovered::covered();
        let measurement = crate::steps::timing::measure();
        let snapshot = drain::begin(self, ctx, tree, excused);
        let mut gated = self.gate_stages(ctx, tree, options, carried, excused, preparation);
        gated
            .run
            .declared_families
            .clone_from(&self.settings.declared);
        drain::finish(self, ctx, tree, options, snapshot.as_ref(), &mut gated.run);
        // `finish` may have made a check incomplete that had passed.
        let unsure: BTreeSet<&str> = (gated.run.outcomes.iter())
            .filter(|(_, outcome)| *outcome == Outcome::Incomplete)
            .map(|(check, _)| check.family())
            .collect();
        gated.finished.retain(|f| !unsure.contains(f.as_str()));
        tree.gate_paths.clear();
        gated.deferred = self.deferred_families(ctx, tree);
        gated.over_budget = self.over_budget(&gated.run.spent, Place::Landing);
        gated.run.wait_time = measurement.finish();
        let gate = started.ended("gate", ctx.clock.now());
        gated.seconds = gate.seconds;
        self.record_gate(&tree.id, options, &gate, &gated.run);
        gated
    }

    /// [`Checks::gate_in`], recording each stage it reaches in `run.stages`.
    fn gate_stages(
        &self,
        ctx: &Context,
        tree: &mut OpenTree,
        options: &RunOptions,
        carried: Option<&Carried>,
        excused: &Excused,
        preparation: GatePreparation<'_>,
    ) -> GateRun {
        let mut run = CheckRun::default();
        let scoping = Stopwatch::start(ctx);
        // Without the changed paths the gate cannot tell which checks the change edited, and
        // would drop them silently, so it fails instead.
        let changes = match worktree_changes(self, ctx, tree) {
            Ok(changed) => changed,
            Err(error) => {
                run.incomplete_families.push((
                    format!("the changed files of the tree cannot be read: {error}"),
                    std::path::PathBuf::new(),
                ));
                return GateRun {
                    run,
                    ..GateRun::default()
                };
            }
        };
        let mut changes = GateChanges::from(&changes);
        changes.remove_deleted_paths(tree);
        changes.rules = self.changed_rules(ctx, tree, changes.paths, options.ticket.as_ref());
        let catches = plan::GateCatches::read_with_history(
            self,
            ctx,
            tree,
            changes.paths,
            options.ticket.as_ref(),
            Arc::clone(preparation.history),
        );
        // A family's listing holds a sample of its checks, plus those its history file requires.
        // That file is written once, from a hub call a cloud machine cannot make, so the
        // checks the ticket holds are required here, before the first listing. Otherwise a
        // switched-off check outside the sample never runs, and the landing is refused.
        tree.signals
            .required
            .extend(held_checks(&catches, options).cloned());
        let required = required_families(&catches, options);
        let (mut among, left_out) = self.gate_scope(ctx, tree, &mut changes, &catches, options);
        run.touched_families = among.iter().map(|(name, _)| (*name).to_owned()).collect();
        self.leave_unselectable(ctx, tree, &mut among, &changes, &catches, options, &mut run);
        self.select_gate_paths(ctx, tree, &mut among, &changes, &required, options);
        run.out_of_scope = left_out;
        let among = self.narrow_for_train(ctx, tree, changes.paths, &catches, options, among);
        let scoped: Vec<String> = among.iter().map(|(name, _)| (*name).to_owned()).collect();
        // `[gate] zero_extra_builds` limits what the gate may build, not what it may carry over.
        // From 2026-12-13 to 2026-12-22 it also turned carrying off, so every pass after a lost
        // race judged the whole scope again: a cloud landing of an `ignite_hub` change ran the
        // `source` family (over 400 s), a clippy build and the release family's tests in each
        // of its eight passes, though one commit landed meanwhile touched nothing of Ignite.
        let (among, carried) = match carried {
            Some(carried) => self.carry(ctx, tree, among, carried, changes.paths),
            None => (among, Vec::new()),
        };
        run.stage(ctx, "finding the scope", scoping);
        // Nothing the commits landed since touch can change a verdict, so nothing is listed,
        // built or run.
        if among.is_empty() && !carried.is_empty() {
            return GateRun {
                run,
                scoped,
                carried,
                ..GateRun::default()
            };
        }
        if let Some(seed) = preparation.seed {
            let outputs: BTreeSet<_> = among
                .iter()
                .flat_map(|(_, family)| {
                    family
                        .needs
                        .iter()
                        .chain(family.list_needs.iter().flatten())
                })
                .filter_map(|product| self.settings.manifest.products.get(product))
                .flat_map(|product| product.outputs.iter().cloned())
                .collect();
            seed(&outputs.into_iter().collect::<Vec<_>>());
        }
        let scope = GateScope {
            run,
            among,
            changes,
            catches,
            scoped,
            carried,
        };
        self.run_beside_train(ctx, tree, options, excused, scope)
    }

    fn run_scoped_gate(
        &self,
        ctx: &Context,
        tree: &mut OpenTree,
        options: &RunOptions,
        excused: &Excused,
        GateScope {
            mut run,
            among,
            mut changes,
            catches,
            scoped,
            carried,
        }: GateScope<'_>,
    ) -> GateRun {
        let required = required_families(&catches, options);
        let priced = pricing::Prices::new(self, ctx, tree, &among, &changes, &catches, options);
        let ctx = priced.as_ref().map_or(ctx, |terms| &terms.ctx);
        let unbuilt = unbuilt(ctx, tree, among.iter().map(|(_, family)| *family));
        let cold = |name: &str, family: &Family| {
            if let Some(prices) = &priced {
                return prices.defer_listing(name, family);
            }
            let needs = family.list_needs.as_ref().unwrap_or(&family.needs);
            let required = family.always_for(changes.paths)
                || family.forces_builds(changes.paths)
                || changes.need_listing(name, family)
                || required.contains(name);
            !required && needs.iter().any(|need| unbuilt.contains(need))
        };
        let digest_baselines =
            super::digest_gate::DigestBaselines::capture(self, ctx, tree, &among, changes.paths);
        let shared = super::prepass::PrepassContext {
            changes: &changes,
            prices: priced.as_ref(),
            catches: &catches,
            unbuilt: &unbuilt,
            excused,
            scoped: &scoped,
            carried: &carried,
        };
        let (prepared, hits, fast_done, pre_running_s) =
            match self.prepare_with_prepass(ctx, tree, &among, options, &cold, &shared, &mut run) {
                super::prepass::PreparedGate::Ready {
                    prepared,
                    hits,
                    fast_done,
                    pre_running_s,
                } => (prepared, hits, fast_done, pre_running_s),
                super::prepass::PreparedGate::Failed(gated) => return *gated,
            };
        let scoped = run.judged(scoped, &prepared);
        let planning = Stopwatch::start(ctx);
        let forced_digests =
            digest_baselines.forced(self, &prepared, options.ticket.as_ref(), changes.paths);
        changes.digest_changed_checks = forced_digests.keys().cloned().collect();
        let landing = options.ticket.as_ref();
        let mut view = gate_view_of(
            self, ctx, tree, &prepared, &hits, &changes, catches, landing,
        );
        digest_baselines.mark_added(&mut view.checks);
        let fails_at_base = landing_view(&mut view, excused);
        if let Some(prices) = &priced {
            prices.filter_catches(self, &mut view, &prepared, &run);
            prices.plan(&mut view, &prepared, &hits, &fast_done);
        }
        let mut gate_plan = self.remember_choice(ctx, changes.paths, view.plan(&ctx.config.gate));
        gate_plan.known_failing.extend(fails_at_base);
        let families = Self::order_planned(prepared, hits, &view, &gate_plan, &fast_done);
        let planned = carried::planned(&families, &fast_done);
        run.stage(ctx, "planning", planning);
        let running = Stopwatch::start(ctx);
        if let Some(prices) = &priced {
            prices.execute(
                self,
                tree,
                families,
                options,
                &mut run,
                &mut gate_plan,
                &view,
            );
        } else {
            self.run_families(ctx, tree, families, options, &mut run);
        }
        let budget = gate_budget(&view.budget(&ctx.config.gate), &gate_plan, unbuilt);
        run.stage(ctx, "running", running);
        let forced = Forced::new(&changes, forced_digests, &gate_plan);
        if let Some(pending) = &mut tree.pending {
            pending.forced = Some(forced);
        } else {
            self.remember_forced(ctx, options, &forced, &run);
        }
        economic_shadow::log(ctx, &run, &view, &gate_plan);
        self.remember_rate(ctx, &gate_plan, &run, pre_running_s + running.seconds(ctx));
        GateRun {
            finished: carried::finished(&planned, &run.outcomes),
            run,
            displaced_catches: gate_plan
                .pricing
                .as_ref()
                .map_or_else(Vec::new, |p| p.displaced_catches.clone()),
            deferred_builds: priced
                .iter()
                .flat_map(|p| p.optional_builds.iter().cloned())
                .collect(),
            price_lines: pricing::lines(&gate_plan),
            left: gate_plan.left().count(),
            left_by_family: left_by_family(&gate_plan),
            budget: Some(budget),
            scoped,
            carried,
            known_failing: gate_plan.known_failing,
            ..GateRun::default()
        }
    }

    fn order_planned(
        prepared: Vec<Prepared>,
        hits: Vec<Option<CachedResult>>,
        view: &plan::GateView,
        gate_plan: &GatePlan,
        fast_done: &BTreeSet<CheckName>,
    ) -> Vec<(String, Vec<Item>)> {
        let mut families = planned_families(prepared, hits, gate_plan);
        if !fast_done.is_empty() {
            for (_, items) in &mut families {
                items.retain(|(k, _)| !fast_done.contains(&k.listed.check));
            }
            families.retain(|(_, items)| !items.is_empty());
        }
        let order = plan::run_order(view, gate_plan);
        let key = |family: &str| order.get(family).copied().unwrap_or(0.0);
        families.sort_by(|a, b| key(&a.0).total_cmp(&key(&b.0)));
        families
    }

    /// Runs every family at once, each on a thread of its own, started in the order given,
    /// which ranks them by the failures they are likely to find first. Once a failure is
    /// confirmed during a landing, only checks that need no build start, for the time that
    /// [`Grace`] gives, and what already passed stays in the cache. A legacy `check` runs every selected check. What each family
    /// found is added to `run` in that order. On 2026-11-19 the gate of a one-card comment change ran its families one after
    /// another for 123 s, though no single family took more than 41 s.
    pub(super) fn run_families(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        families: Vec<(String, Vec<Item>)>,
        options: &RunOptions,
        run: &mut CheckRun,
    ) {
        let grace = Arc::new(Grace::new(ctx));
        self.run_families_within(ctx, tree, families, options, run, &grace);
    }

    /// [`Checks::run_families`], as one of several calls that share `grace`: the time the gate
    /// goes on for after its first confirmed failure.
    fn run_families_within(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        families: Vec<(String, Vec<Item>)>,
        options: &RunOptions,
        run: &mut CheckRun,
        grace: &Arc<Grace>,
    ) {
        if ctx.config.gate.streaming() {
            return drain::queue(self, ctx, tree, families, options, run, grace);
        }
        let _pending = self.stage_execution_builds(ctx, tree, &families, options);
        let stop = AtomicBool::new(false);
        let stop = (options.verb != "check").then(|| super::execute::Stop::fail_fast(&stop));
        let ran = super::prepare::on_threads(families, |(family, items), own| {
            self.execute(ctx, tree, &family, items, options, own, stop);
        });
        for ((), own) in ran {
            run.absorb(own);
        }
    }

    /// Remembers what `gate_plan` chose by score, before any of it runs, so the change's next
    /// gate spends no second budget (see `spent`), and returns the plan.
    ///
    /// The choice is remembered whatever becomes of the run. It was once remembered only when
    /// the gate passed, and on 2026-11-20 neither the two `ignite check`s of a one-card comment
    /// change nor its first landing passed, because a file was missing from the machine's cache.
    /// The landing was cut off by daemon restarts and run again five times in 13 minutes, and
    /// each run found the checks the run before had finished in the cache, where they cost
    /// nothing, and spent a fresh budget on the next checks by score: about 2,100 checks and two
    /// builds of a product the change does not touch. The landing after it ran 1,685 more
    /// checks for the same reason.
    fn remember_choice(
        &self,
        ctx: &Context,
        changed: &[String],
        gate_plan: ignite_core::gate::GatePlan,
    ) -> ignite_core::gate::GatePlan {
        let conn = self.cache.conn();
        let memory = super::spent::GateMemory(&conn);
        let chosen = pricing::choices(&gate_plan, &memory, changed);
        memory.chose(ctx.clock.now(), changed, &chosen);
        gate_plan
    }

    /// Remembers which digest-forced checks of `forced` passed in `run`, so a later gate of the
    /// same change scores them like any other check while their digests stay as they were (see
    /// `digest_gate`). A check that failed is forgotten, so it stays forced.
    pub(super) fn remember_digest_passes(
        &self,
        ctx: &Context,
        options: &RunOptions,
        changed: &[String],
        forced: &BTreeMap<CheckName, String>,
        run: &CheckRun,
    ) {
        if forced.is_empty() {
            return;
        }
        let mut passed = BTreeMap::new();
        let mut failed = BTreeSet::new();
        for (check, outcome) in &run.outcomes {
            let Some(digest) = forced.get(check) else {
                continue;
            };
            if *outcome == Outcome::Pass {
                passed.insert(check.clone(), digest.clone());
            } else {
                failed.insert(check.clone());
            }
        }
        if passed.is_empty() && failed.is_empty() {
            return;
        }
        let conn = self.cache.conn();
        super::spent::GateMemory(&conn).passed_digests(
            ctx.clock.now(),
            options.ticket.as_ref(),
            changed,
            &passed,
            &failed,
        );
    }

    /// Remembers the rate the gate's check commands achieved over `running_s`, the seconds the
    /// running stage took, so the next budget's seconds convert at the load of the moment (see
    /// `spent`).
    ///
    /// Measure elapsed time across parallel families only if the gate ran all its checks.
    fn remember_rate(
        &self,
        ctx: &Context,
        gate_plan: &ignite_core::gate::GatePlan,
        run: &CheckRun,
        running_s: f64,
    ) {
        let ran_all = run.build_failures.is_empty()
            && run.skipped == 0
            && !run.outcomes.iter().any(|(_, o)| *o == Outcome::Fail);
        if ran_all {
            let conn = self.cache.conn();
            let billions = gate_plan.scored_cost + gate_plan.forced_cost;
            super::spent::GateMemory(&conn).observe(ctx.clock.now(), billions, running_s);
        }
    }
}

impl GateRun {
    /// The confirmed check failures when they are the gate's only faults.
    pub(crate) fn confirmed_failures(&self) -> Option<Vec<CheckName>> {
        let run = &self.run;
        let only_failures = run.build_failures.is_empty()
            && run.incomplete_families.is_empty()
            && !run.failures.is_empty()
            && run.failures.iter().all(|f| f.outcome == Outcome::Fail);
        (!run.passed() && only_failures)
            .then(|| run.failures.iter().map(|f| f.check.clone()).collect())
    }

    /// Counts the seconds since `opening`, when the gate began opening its tree, as the gate's
    /// first stage and in its total.
    pub(crate) fn opened(&mut self, ctx: &Context, opening: Stopwatch) {
        let now = ctx.clock.now();
        let at = now.plus_seconds(-self.seconds);
        self.run
            .stages
            .insert(0, opening.ended("opening the tree", at));
        self.seconds = opening.ended("gate", now).seconds;
    }
}

/// The checks whose regression the landing's ticket holds.
fn held_checks<'a>(
    catches: &'a plan::GateCatches,
    options: &'a RunOptions,
) -> impl Iterator<Item = &'a CheckName> {
    catches
        .regressions
        .iter()
        .filter(|(_, ticket)| options.ticket.as_ref() == Some(*ticket))
        .map(|(check, _)| check)
}

/// The families holding a required check, for a regression fix or a recent product catch.
pub(super) fn required_families<'a>(
    catches: &'a plan::GateCatches,
    options: &'a RunOptions,
) -> BTreeSet<&'a str> {
    held_checks(catches, options)
        .chain(&catches.recent)
        .map(CheckName::family)
        .collect()
}

/// Keeps the checks the gate selected and passes cache hits only where it chose to use them.
pub(super) fn planned_families(
    prepared: Vec<Prepared>,
    hits: Vec<Option<CachedResult>>,
    gate_plan: &GatePlan,
) -> Vec<(String, Vec<Item>)> {
    let to_run: Vec<&CheckName> = gate_plan.run.iter().map(|p| &p.check).collect();
    let cached: Vec<&CheckName> = gate_plan.cached.iter().map(|p| &p.check).collect();
    let mut hits = hits.into_iter();
    prepared
        .into_iter()
        .map(|family| {
            let items = family
                .keyed
                .into_iter()
                .map(|k| (k, hits.next().flatten()))
                .filter(|(k, _)| {
                    to_run.contains(&&k.listed.check) || cached.contains(&&k.listed.check)
                })
                .map(|(k, hit)| {
                    let hit = hit.filter(|_| cached.contains(&&k.listed.check));
                    (k, hit)
                })
                .collect();
            (family.family, items)
        })
        .collect()
}

/// How many checks of each family `plan` leaves to tip verification.
fn left_by_family(plan: &ignite_core::gate::GatePlan) -> BTreeMap<String, usize> {
    plan.left().fold(BTreeMap::new(), |mut left, check| {
        *left.entry(check.check.family().to_owned()).or_insert(0) += 1;
        left
    })
}

/// The counts and costs of each part of `plan`.
pub(super) fn gate_budget(
    budget: &ignite_core::budget::Budget,
    plan: &ignite_core::gate::GatePlan,
    unbuilt: BTreeSet<String>,
) -> GateBudget {
    use ignite_core::gate::{Planned, Why};
    let part = |planned: &[&Planned]| (planned.len(), planned.iter().map(|p| p.cost).sum::<f64>());
    let (scored, forced): (Vec<&Planned>, Vec<&Planned>) =
        plan.run.iter().partition(|p| p.why == Why::Scored);
    let cached: Vec<&Planned> = plan.cached.iter().collect();
    GateBudget {
        seconds: budget.seconds,
        rate: budget.rate,
        // What the run checks spend includes the start-ups of the families they start.
        scored: (scored.len(), plan.scored_cost),
        forced: (forced.len(), plan.forced_cost),
        cached: part(&cached),
        paid: plan.paid_cost,
        past_budget: (plan.past_budget.len(), cost_of(&plan.past_budget)),
        cold: (plan.cold.len(), cost_of(&plan.cold)),
        below: (plan.tip.len(), cost_of(&plan.tip)),
        held: (plan.held.len(), cost_of(&plan.held)),
        unbuilt,
    }
}

/// The `gate`, `budget`, `build`, `listed`, `slow` and `took` lines, a second `budget` line
/// naming the families past their family budget, the failures and the `tip` line of a gate's
/// output.
/// Check seconds and build seconds are on lines of their own, so a landing that was slow
/// because it compiled shows as that.
pub(crate) fn gate_lines(gated: &GateRun) -> Vec<(String, String)> {
    let run = &gated.run;
    let total = run.outcomes.len();
    let verdict = if run.passed() {
        "all passed".to_owned()
    } else {
        counts(run)
    };
    let mut lines = vec![(
        "gate".to_owned(),
        format!(
            "{total} checks: {} from cache, {} run, {verdict} in {:.0} s of running checks",
            run.from_cache, run.ran, run.wall_s
        ),
    )];
    if let Some(budget) = &gated.budget {
        lines.push(budget_line(budget));
    }
    lines.extend(gated.price_lines.clone());
    if !gated.deferred_builds.is_empty() {
        lines.push((
            "deferred".to_owned(),
            format!("candidate builds {}", gated.deferred_builds.join(", ")),
        ));
    }
    lines.extend(over_budget_line(gated));
    lines.push(build_line(run, gated.budget.as_ref()));
    lines.extend(listed_line(run));
    lines.extend(slow_line(run));
    lines.extend(took_line(run, gated.seconds));
    lines.extend(failure_lines(run));
    lines.extend(run.build_failures.iter().filter_map(|(product, output)| {
        let log = std::fs::File::open(output).ok()?;
        let mut log = std::io::BufReader::new(log.take(4096)).lines();
        if !log.next()?.ok()?.starts_with(crate::build::NOT_STARTED) {
            return None;
        }
        let detail = log.next()?.ok()?;
        detail
            .starts_with(crate::build::DISK_ADMISSION_PREFIX)
            .then(|| ("disk".to_owned(), format!("{product}: {detail}")))
    }));
    lines.extend(gated.base.clone().map(|base| ("base".to_owned(), base)));
    lines.extend(stopped_line(run));
    lines.extend(notes::scope_lines(run));
    lines.extend(carried_line(gated));
    lines.extend(known_line(gated));
    lines.extend(notes::tip_line(gated));
    lines.extend(gated.run.left_whole_line());
    lines.extend(gated.run.unselectable_line());
    lines.extend(deferred_line(gated));
    lines.extend(unmeasured_line(gated));
    lines
}

/// `(3, 1204.4)` as `3 checks (1,204 billion)`.
fn part_text((count, billions): (usize, f64)) -> String {
    let word = if count == 1 { "check" } else { "checks" };
    format!(
        "{} {word} ({} billion)",
        plan::thousands(count),
        billions_text(billions)
    )
}

/// The `build` line: the seconds spent making products current, apart from running checks,
/// and the products the tree had never built.
fn build_line(run: &CheckRun, budget: Option<&GateBudget>) -> (String, String) {
    if run.builds.is_empty() {
        return ("build".to_owned(), "nothing built".to_owned());
    }
    let seconds: f64 = run.builds.iter().map(|b| b.wall_s).sum();
    let count = run.builds.len();
    let word = if count == 1 { "product" } else { "products" };
    let cold: Vec<&str> = run
        .builds
        .iter()
        .map(|b| b.product.as_str())
        .filter(|product| budget.is_some_and(|b| b.unbuilt.contains(*product)))
        .collect();
    let cold = if cold.is_empty() {
        String::new()
    } else {
        format!("; never built here before: {}", cold.join(", "))
    };
    (
        "build".to_owned(),
        format!("{seconds:.0} s building {count} {word}{cold}"),
    )
}

/// The `stopped` line: what the gate did not list or run because it stopped at the first fault.
fn stopped_line(run: &CheckRun) -> Option<(String, String)> {
    let families = run.unlisted.len();
    let checks = run.skipped;
    let mut parts = Vec::new();
    if families > 0 {
        let word = if families == 1 { "family" } else { "families" };
        parts.push(format!("{families} {word} not listed"));
    }
    if checks > 0 {
        let word = if checks == 1 { "check" } else { "checks" };
        parts.push(format!(
            "{} {word} not run",
            plan::thousands(checks as usize)
        ));
    }
    (!parts.is_empty()).then(|| {
        (
            "stopped".to_owned(),
            format!("at the first fault: {}", parts.join(", ")),
        )
    })
}
