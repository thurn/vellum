//! Fast pre-pass of the landing gate: runs always-set families that need no compiled or unbuilt
//! product before starting heavy builds, so cheap failures (formatting, commit rules, source
//! rules, line-cap checks) refuse a landing in seconds instead of after minutes of
//! compilation.
//!
//! Every family of the pre-pass runs to its end, even after one of them has failed. The
//! pre-pass once shared the rest of the gate's stop at the first confirmed failure, so a
//! change that broke two of these families (a source rule and a client source rule, say) saw
//! only the first refusal, fixed it, and found the second on its next `ignite land`. In the
//! two days to December 18, 2026, the fleet's three machines refused 105 landings for failed
//! checks, and 6 of them were a pre-pass family failing right after a refusal for another
//! pre-pass family (5 times `source` and then `client-source`). These families build nothing
//! and run in seconds, so finishing them costs little, and the refusal names every cheap
//! failure at once.

use std::collections::BTreeSet;

use ignite_core::ids::CheckName;
use ignite_core::inputs;
use ignite_core::manifest::{Family, InputPattern, Product};
use ignite_core::protocol::hub::CachedResult;

use super::early::starts_early;
use super::execute::Stop;
use super::gate::carried;
use super::gate::pricing::Prices;
use super::gate::{Excused, GateRun, gate_budget, planned_families, required_families};
use super::landing_view::landing_view;
use super::plan;
use super::scope::GateChanges;
use super::time_lines::Stopwatch;
use super::verbs::gate_view_of;
use super::{CheckRun, Checks, OpenTree, Prepared, RunOptions};
use crate::server::Context;

/// Outcome of preparing all in-scope families, running the fast pre-pass first when present.
pub(super) enum PreparedGate {
    /// Listing and any fast pre-pass passed; ready to plan and run the remaining families.
    Ready {
        prepared: Vec<Prepared>,
        hits: Vec<Option<CachedResult>>,
        fast_done: BTreeSet<CheckName>,
        pre_running_s: f64,
    },
    /// A listing or fast pre-pass check failed; stop immediately.
    Failed(Box<GateRun>),
}

/// Inputs shared between the fast pre-pass and the rest of the gate.
pub(super) struct PrepassContext<'a> {
    pub changes: &'a GateChanges<'a>,
    pub prices: Option<&'a Prices>,
    pub catches: &'a plan::GateCatches,
    pub unbuilt: &'a BTreeSet<String>,
    pub excused: &'a Excused,
    pub scoped: &'a [String],
    pub carried: &'a [String],
}

pub(super) type ListedGroup = (Vec<Prepared>, Vec<Option<CachedResult>>);

/// Families whose checks the gate has already run, and those only listed with them.
pub(super) struct FastDone {
    pub(super) prepared: Vec<Prepared>,
    pub(super) hits: Vec<Option<CachedResult>>,
    pub(super) done: BTreeSet<CheckName>,
    /// Families whose every planned check passed before the next listing starts.
    pub(super) finished: BTreeSet<String>,
    pub(super) running_s: f64,
}

impl FastDone {
    /// Families listed without running any of their checks.
    pub(super) fn listed((prepared, hits): ListedGroup) -> Self {
        Self {
            prepared,
            hits,
            done: BTreeSet::new(),
            finished: BTreeSet::new(),
            running_s: 0.0,
        }
    }

    /// Adds what `other`, a later part of the gate, listed and ran.
    pub(super) fn and(mut self, other: Self) -> Self {
        self.prepared.extend(other.prepared);
        self.hits.extend(other.hits);
        self.done.extend(other.done);
        self.finished.extend(other.finished);
        self.running_s += other.running_s;
        self
    }

    fn ready(self) -> PreparedGate {
        PreparedGate::Ready {
            prepared: self.prepared,
            hits: self.hits,
            fast_done: self.done,
            pre_running_s: self.running_s,
        }
    }
}

/// A full landing also runs its overlap checks first, when they are in the no-build pre-pass.
fn overlap_checks<'a>(ctx: &'a Context, options: &RunOptions) -> &'a [CheckName] {
    if options.verb == "land" {
        &ctx.config.land.recheck_on_overlap
    } else {
        &[]
    }
}

fn product_needs_work(product: &Product, changed: &[String]) -> bool {
    product.uses_build_slot()
        || product.inputs.iter().any(|input| match input {
            InputPattern::Path(pattern) => changed
                .iter()
                .any(|file| inputs::path_matches(pattern, file)),
            _ => true,
        })
}

impl Checks {
    /// Whether `family` belongs to the fast pre-pass: it is in the always set for `changed`,
    /// does not compile (`builds` or `compiles_in_adapter`), needs no shared resource, and every
    /// product it needs is already built, non-compiled, and untouched by `changed`.
    pub(super) fn is_fast_prepass(
        &self,
        family: &Family,
        changed: &[String],
        unbuilt: &BTreeSet<String>,
    ) -> bool {
        family.always_for(changed)
            && !family.builds
            && !family.compiles_in_adapter
            && family.resources.is_empty()
            && family
                .needs
                .iter()
                .chain(family.list_needs.iter().flatten())
                .all(|product| {
                    !unbuilt.contains(product)
                        && !self
                            .settings
                            .manifest
                            .products
                            .get(product)
                            .is_some_and(|p| product_needs_work(p, changed))
                })
    }

    /// Lists all `among` families, running the fast pre-pass first and the opted-in families
    /// beside the remaining listings.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn prepare_with_prepass(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        among: &[(&str, &Family)],
        options: &RunOptions,
        cold: super::prepare::Cold<'_>,
        shared: &PrepassContext<'_>,
        run: &mut CheckRun,
    ) -> PreparedGate {
        let is_fast =
            |family: &Family| self.is_fast_prepass(family, shared.changes.paths, shared.unbuilt);
        let early = |name: &str, family: &Family| {
            starts_early(name, family, options, cold, shared.changes.paths)
        };
        let has_listing_peer = among
            .iter()
            .any(|(name, family)| !is_fast(family) && !early(name, family));
        // Run opted-in families with the other early checks when there is listing work to
        // overlap. Otherwise keep the fast pre-pass, including its overlap checks.
        let (fast, rest): (Vec<_>, Vec<_>) = among.iter().copied().partition(|(name, family)| {
            is_fast(family) && !(has_listing_peer && early(name, family))
        });
        // A check must list and run the remaining families even if a fast check fails.
        let first = overlap_checks(ctx, options);
        let has_first = fast
            .iter()
            .any(|(family, _)| first.iter().any(|check| check.family() == *family));
        if options.verb == "check" && !ctx.config.gate.streaming()
            || fast.is_empty()
            || rest.is_empty() && !has_first
        {
            tree.begin_named();
            return match self.list_beside_lints(ctx, tree, among, options, cold, shared, run) {
                Ok(done) => done.ready(),
                Err(failed) => PreparedGate::Failed(failed),
            };
        }
        let fast_done =
            match self.run_fast_prepass(ctx, tree, &fast, &rest, options, shared, None, run) {
                Ok(done) => done,
                Err(mut failed) => {
                    let priority_failed = !first.is_empty()
                        && failed
                            .run
                            .failures
                            .iter()
                            .any(|failure| first.contains(&failure.check));
                    let (fast_rest, slow_rest): (Vec<_>, Vec<_>) = rest
                        .iter()
                        .copied()
                        .partition(|(_, family)| is_fast(family));
                    if !priority_failed
                        && !fast_rest.is_empty()
                        && !tree.halted()
                        && !crate::steps::stop_requested()
                    {
                        self.finish_fast_rest(
                            ctx,
                            tree,
                            &fast_rest,
                            &slow_rest,
                            options,
                            shared,
                            &mut failed,
                        );
                    }
                    return PreparedGate::Failed(failed);
                }
            };
        tree.begin_named();
        match self.list_beside_lints(ctx, tree, &rest, options, cold, shared, run) {
            Ok(rest) => fast_done.and(rest).ready(),
            Err(mut failed) => {
                failed.finished.extend(fast_done.finished);
                PreparedGate::Failed(failed)
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn list_group(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        families: &[(&str, &Family)],
        options: &RunOptions,
        cold: super::prepare::Cold<'_>,
        shared: &PrepassContext<'_>,
        run: &mut CheckRun,
    ) -> Result<ListedGroup, Box<GateRun>> {
        let listing = Stopwatch::start(ctx);
        let listing_wait = crate::steps::waiting("listing check families");
        let own = shared.catches.regressions.iter();
        let own = own.filter(|(_, ticket)| options.ticket.as_ref() == Some(*ticket));
        // A family that is not listed whole here is listed for the checks the gate must name:
        // those the landing repairs and the recent product catches.
        let own = own.map(|(check, _)| check);
        let named = own.chain(&shared.catches.recent);
        let mut prepared = if let Some(prices) = shared.prices {
            self.prepare_families(
                ctx,
                tree,
                families,
                options,
                run,
                Some(&super::prepare::Gating {
                    cold,
                    defer: &|run| prices.defer_refused(run),
                }),
                &self.scopes_with(ctx, &prices.scopes, named, options),
                None,
            )
        } else {
            let scopes = self.scopes_with(ctx, &std::collections::BTreeMap::new(), named, options);
            self.prepare_gate(ctx, tree, families, options, run, cold, &scopes)
        };
        let required = required_families(shared.catches, options);
        self.leave_unmeasured(&mut prepared, shared.changes.paths, &required, run);
        for family in &mut prepared {
            family.keep(|_| true, run);
        }
        let judging = Stopwatch::start(ctx);
        self.leave_unaffected(ctx, tree, &mut prepared, shared.changes, run);
        run.slow(ctx, "judging the listed checks", judging);
        drop(listing_wait);
        run.stage(ctx, "listing", listing);
        if !run.passed() {
            return Err(Box::new(GateRun {
                run: std::mem::take(run),
                scoped: shared.scoped.to_vec(),
                carried: shared.carried.to_vec(),
                ..GateRun::default()
            }));
        }
        let hits = self.lookup_in_tree(ctx, tree, &prepared, options);
        Ok((prepared, hits))
    }

    /// Runs every check of `families` at once, each family on a thread of its own. One family's
    /// failure neither cancels nor skips another's checks (see the module's comment); only the
    /// caller's `stop` does. What each found is added to `run` in the order given.
    fn run_to_the_end(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        families: Vec<(String, Vec<super::gate::Item>)>,
        options: &RunOptions,
        stop: Option<Stop<'_>>,
        run: &mut CheckRun,
    ) {
        let ran = super::prepare::on_threads(families, |(family, items), own| {
            self.execute(ctx, tree, &family, items, options, own, stop);
        });
        for ((), own) in ran {
            run.absorb(own);
        }
    }

    /// Lists and runs `fast`, and names the families of `rest` as unlisted when that finds a
    /// fault.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn run_fast_prepass(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        fast: &[(&str, &Family)],
        rest: &[(&str, &Family)],
        options: &RunOptions,
        shared: &PrepassContext<'_>,
        stop: Option<Stop<'_>>,
        run: &mut CheckRun,
    ) -> Result<FastDone, Box<GateRun>> {
        let priority = if stop.is_none() {
            overlap_checks(ctx, options)
        } else {
            &[]
        };
        let (first, later): (Vec<_>, Vec<_>) = fast
            .iter()
            .copied()
            .partition(|(name, _)| priority.iter().any(|check| check.family() == *name));
        let list = |families, unlisted: &[(&str, &Family)], run: &mut CheckRun| {
            self.list_group(ctx, tree, families, options, &|_, _| false, shared, run)
                .map(FastDone::listed)
                .map_err(|mut failed| {
                    failed
                        .run
                        .unlisted
                        .extend(unlisted.iter().map(|(name, _)| (*name).to_owned()));
                    failed
                })
        };
        let mut listed = FastDone::listed((Vec::new(), Vec::new()));
        if !first.is_empty() {
            let unlisted: Vec<_> = later.iter().chain(rest).copied().collect();
            let first = list(&first, &unlisted, run)?;
            listed = self.run_listed_fast(
                ctx, tree, options, shared, first, priority, &unlisted, stop, run,
            )?;
        }
        if !later.is_empty() {
            let later = list(&later, rest, run).map_err(|mut failed| {
                failed.finished.append(&mut listed.finished);
                failed
            })?;
            listed = listed.and(later);
        }
        self.run_listed_fast(ctx, tree, options, shared, listed, &[], rest, stop, run)
    }

    /// Runs the chosen checks from an already listed group. A passing group keeps both its
    /// listing and the names it answered for the rest of the gate.
    #[allow(clippy::too_many_arguments)]
    fn run_listed_fast(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        options: &RunOptions,
        shared: &PrepassContext<'_>,
        mut listed: FastDone,
        priority: &[CheckName],
        rest: &[(&str, &Family)],
        stop: Option<Stop<'_>>,
        run: &mut CheckRun,
    ) -> Result<FastDone, Box<GateRun>> {
        let mut fast_view = gate_view_of(
            self,
            ctx,
            tree,
            &listed.prepared,
            &listed.hits,
            shared.changes,
            shared.catches.clone(),
            options.ticket.as_ref(),
        );
        let fails_at_base = landing_view(&mut fast_view, shared.excused);
        if let Some(prices) = shared.prices {
            prices.plan(&mut fast_view, &listed.prepared, &listed.hits, &listed.done);
        }
        let mut fast_plan = fast_view.plan(&ctx.config.gate);
        fast_plan.known_failing.extend(fails_at_base);
        let mut fast_families =
            planned_families(listed.prepared.clone(), listed.hits.clone(), &fast_plan);
        let planned = carried::planned(&fast_families, &listed.done);
        let mut postponed = 0;
        for (_, items) in &mut fast_families {
            items.retain(|(keyed, _)| {
                let name = &keyed.listed.check;
                if listed.done.contains(name) {
                    return false;
                }
                let selected = priority.is_empty() || priority.contains(name);
                postponed += u32::from(!selected);
                selected
            });
        }
        fast_families.retain(|(_, items)| !items.is_empty());
        let fast_order = plan::run_order(&fast_view, &fast_plan);
        let fast_key = |family: &str| fast_order.get(family).copied().unwrap_or(0.0);
        fast_families.sort_by(|a, b| fast_key(&a.0).total_cmp(&fast_key(&b.0)));
        let pre_running = Stopwatch::start(ctx);
        self.run_to_the_end(ctx, tree, fast_families, options, stop, run);
        listed.running_s += pre_running.seconds(ctx);
        run.stage(ctx, "running", pre_running);
        listed.finished = carried::finished(&planned, &run.outcomes);
        if !run.passed() {
            run.skipped += postponed;
            run.unlisted
                .extend(rest.iter().map(|(name, _)| (*name).to_owned()));
            return Err(Box::new(GateRun {
                run: std::mem::take(run),
                budget: Some(gate_budget(
                    &fast_view.budget(&ctx.config.gate),
                    &fast_plan,
                    shared.unbuilt.clone(),
                )),
                scoped: shared.scoped.to_vec(),
                carried: shared.carried.to_vec(),
                known_failing: fast_plan.known_failing,
                finished: listed.finished,
                ..GateRun::default()
            }));
        }
        listed
            .done
            .extend(run.outcomes.iter().map(|(c, _)| c.clone()));
        Ok(listed)
    }

    /// After `fast` failed, runs any remaining no-build always-set families in `fast_rest` (such
    /// as `early = true` source or format rules that would otherwise run beside listing builds) so
    /// one refusal reports every cheap failure without starting builds or slow listings.
    #[allow(clippy::too_many_arguments)]
    fn finish_fast_rest(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        fast_rest: &[(&str, &Family)],
        slow_rest: &[(&str, &Family)],
        options: &RunOptions,
        shared: &PrepassContext<'_>,
        failed: &mut GateRun,
    ) {
        let mut more = CheckRun::default();
        let (more_run, more_finished, more_known) = match self.run_fast_prepass(
            ctx, tree, fast_rest, slow_rest, options, shared, None, &mut more,
        ) {
            Ok(done) => (more, done.finished, Vec::new()),
            Err(more_failed) => (
                more_failed.run,
                more_failed.finished,
                more_failed.known_failing,
            ),
        };
        let mut unlisted = std::mem::take(&mut failed.run.unlisted);
        unlisted.retain(|name| !fast_rest.iter().any(|(fast, _)| *fast == name));
        failed.run.absorb(more_run);
        for name in failed.run.unlisted.drain(..) {
            if !unlisted.contains(&name) {
                unlisted.push(name);
            }
        }
        failed.run.unlisted = unlisted;
        failed.finished.extend(more_finished);
        for known in more_known {
            if !failed.known_failing.contains(&known) {
                failed.known_failing.push(known);
            }
        }
    }

    /// Runs every `early = true` always-set family whose checks are not in `already` or `excused`,
    /// before a landing retry starts heavier rechecks. Returns confirmed failures, build failures,
    /// and passing verdicts so a listing or unrelated infrastructure fault cannot obscure the
    /// retry.
    pub(crate) fn run_early_for_recheck(
        &self,
        ctx: &Context,
        tree: &ignite_core::ids::TreeId,
        options: &RunOptions,
        already: &[CheckName],
        excused: &Excused,
    ) -> CheckRun {
        self.run_prepass_families(
            ctx,
            tree,
            options,
            already,
            excused,
            true,
            |_, family, changed, _| family.early && family.always_for(changed),
        )
    }

    /// Runs every no-build always-set pre-pass family whose checks are not in `already` or
    /// `excused`, after a repair recheck has already failed. Only confirmed failures and passing
    /// verdicts are returned, so a listing or infrastructure fault here cannot obscure the
    /// recheck's own refusal.
    pub(crate) fn run_fast_prepass_after_failure(
        &self,
        ctx: &Context,
        tree: &ignite_core::ids::TreeId,
        options: &RunOptions,
        already: &[CheckName],
        excused: &Excused,
    ) -> CheckRun {
        self.run_prepass_families(
            ctx,
            tree,
            options,
            already,
            excused,
            false,
            super::Checks::is_fast_prepass,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn run_prepass_families(
        &self,
        ctx: &Context,
        tree: &ignite_core::ids::TreeId,
        options: &RunOptions,
        already: &[CheckName],
        excused: &Excused,
        keep_build_failed: bool,
        include: impl Fn(&Checks, &Family, &[String], &BTreeSet<String>) -> bool,
    ) -> CheckRun {
        let Ok((checks, mut open)) = self.open_scoped(ctx, tree, options.manifest_stage(), None)
        else {
            return CheckRun::default();
        };
        if open.halted() || crate::steps::stop_requested() {
            return CheckRun::default();
        }
        let Ok(worktree) = super::verbs::worktree_changes(&checks, ctx, &open) else {
            return CheckRun::default();
        };
        let mut changes = GateChanges::from(worktree.as_ref());
        changes.remove_deleted_paths(&mut open);
        let families: Vec<_> = checks
            .families()
            .filter(|(_, family)| {
                family.kind == ignite_core::manifest::Kind::Regression
                    && !family.scheduled(&ctx.config)
                    && family.gate_admits(changes.paths)
            })
            .collect();
        let unbuilt = super::verbs::unbuilt(ctx, &open, families.iter().map(|(_, family)| *family));
        let mut selected: Vec<_> = families
            .into_iter()
            .filter(|(_, family)| include(&checks, family, changes.paths, &unbuilt))
            .collect();
        if selected.is_empty() {
            return CheckRun::default();
        }
        changes.rules = checks.changed_rules(ctx, &open, changes.paths, options.ticket.as_ref());
        let catches =
            plan::GateCatches::read(&checks, ctx, &open, changes.paths, options.ticket.as_ref());
        // Use the gate's edited-file listing here too. The named recheck still covers
        // recorded failures that the early pass did not answer.
        let required = required_families(&catches, options);
        checks.select_gate_paths(ctx, &mut open, &mut selected, &changes, &required, options);
        // Priced as the gate prices them, so that a family with `gate_edited_packages = true`
        // builds only the packages the gate would.
        let priced = Prices::new(&checks, ctx, &open, &selected, &changes, &catches, options);
        let ctx = priced.as_ref().map_or(ctx, |prices| &prices.ctx);
        let unbuilt = super::verbs::unbuilt(ctx, &open, selected.iter().map(|(_, family)| *family));
        let shared = PrepassContext {
            changes: &changes,
            prices: priced.as_ref(),
            catches: &catches,
            unbuilt: &unbuilt,
            excused,
            scoped: &[],
            carried: &[],
        };
        let mut run = CheckRun::default();
        let cold = |name: &str, family: &Family| {
            priced
                .as_ref()
                .is_some_and(|prices| prices.defer_listing(name, family))
        };
        let Ok((prepared, hits)) =
            checks.list_group(ctx, &open, &selected, options, &cold, &shared, &mut run)
        else {
            return CheckRun::default();
        };
        let already: BTreeSet<&CheckName> = already.iter().collect();
        let mut view = gate_view_of(
            &checks,
            ctx,
            &open,
            &prepared,
            &hits,
            &changes,
            catches.clone(),
            options.ticket.as_ref(),
        );
        let _ = landing_view(&mut view, excused);
        if let Some(prices) = &priced {
            prices.filter_catches(&checks, &mut view, &prepared, &run);
            prices.plan(&mut view, &prepared, &hits, &BTreeSet::new());
        }
        let plan = view.plan(&ctx.config.gate);
        let mut planned = planned_families(prepared, hits, &plan);
        for (_, items) in &mut planned {
            items.retain(|(keyed, _)| {
                !already.contains(&keyed.listed.check) && !excused.contains_key(&keyed.listed.check)
            });
        }
        planned.retain(|(_, items)| !items.is_empty());
        if planned.is_empty() {
            return CheckRun::default();
        }
        let mut ran = CheckRun::default();
        checks.run_to_the_end(ctx, &open, planned, options, None, &mut ran);
        keep_prepass_verdicts(ran, keep_build_failed)
    }
}

fn keep_prepass_verdicts(ran: CheckRun, keep_build_failed: bool) -> CheckRun {
    use ignite_core::protocol::Outcome;
    use ignite_core::protocol::hub::IncompleteReason;

    let mut kept = CheckRun::default();
    for failure in ran.failures {
        let unbuilt = keep_build_failed
            && failure.outcome == Outcome::Incomplete
            && failure.reason == Some(IncompleteReason::BuildFailed);
        // The outcome and the build stay with the failure. Without them the run counted as
        // passed, and a landing pushed code that did not compile.
        if unbuilt {
            (kept.outcomes).push((failure.check.clone(), Outcome::Incomplete));
        }
        if unbuilt || failure.outcome == Outcome::Fail {
            kept.failures.push(failure);
        }
    }
    for (check, outcome) in ran.outcomes {
        if outcome != Outcome::Incomplete {
            kept.outcomes.push((check, outcome));
        }
    }
    if keep_build_failed {
        kept.build_failures = ran.build_failures;
    }
    kept.passed_keys = ran.passed_keys;
    kept.verified_inputs = ran.verified_inputs;
    kept.from_cache = ran.from_cache;
    kept.ran = ran.ran;
    kept.wall_s = ran.wall_s;
    kept.spent = ran.spent;
    kept
}
