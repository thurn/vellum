//! A gate's build permissions apply to listing as well as execution. The same
//! meter observes each command, including retries, and only the owner's build CPU.

use super::grace::Grace;
use super::scope_packages::{
    add_scoped_packages, edited_packages, listed_members, merge_packages, scoped_always_product,
    scoped_repair_packages,
};
use super::{
    BTreeMap, BTreeSet, CachedResult, CheckName, CheckRun, Checks, Context, Family, GateChanges,
    GatePlan, Item, OpenTree, Outcome, Prepared, RunOptions, TreeId, plan,
};
use ignite_core::gate::{Allowance, Why};
use ignite_core::protocol::Usage;
use ignite_core::protocol::hub::CheckState;
use ignite_core::score::BILLIONS_PER_CPU_SECOND;
use ignite_core::traits::{
    BuildFor, BuildResult, Builds, CommandSpec, Launcher, PendingGuard, RunResult, Yields,
};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

pub(in crate::checks) struct Prices {
    pub(in crate::checks) ctx: Context,
    pub(in crate::checks) scopes: BTreeMap<String, Vec<String>>,
    meter: Arc<Meter>,
    families: BTreeMap<String, Vec<String>>,
    compiling_adapters: BTreeSet<String>,
    pub(super) optional_builds: BTreeSet<String>,
}

struct Meter {
    sealed: AtomicBool,
    outputs: PathBuf,
    builds: Arc<dyn Builds>,
    launcher: Arc<dyn Launcher>,
    spent: Mutex<f64>,
    whole: BTreeSet<String>,
    packages: BTreeMap<String, Vec<String>>,
    test_products: BTreeSet<String>,
    current: BTreeSet<String>,
    /// Each product the meter refused to build, with the output its refusal names.
    refused: Mutex<BTreeSet<(String, PathBuf)>>,
}

impl Meter {
    fn new(
        checks: &Checks,
        ctx: &Context,
        whole: BTreeSet<String>,
        packages: BTreeMap<String, Vec<String>>,
        current: BTreeSet<String>,
    ) -> Self {
        Self {
            sealed: AtomicBool::new(false),
            outputs: checks.settings.outputs.clone(),
            builds: ctx.builds.clone(),
            launcher: ctx.launcher.clone(),
            spent: Mutex::default(),
            test_products: checks
                .families()
                .filter_map(|(name, _)| checks.pair_product(name).map(str::to_owned))
                .collect(),
            whole,
            packages,
            current,
            refused: Mutex::default(),
        }
    }

    fn charge(&self, usage: &Usage) {
        *self
            .spent
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) += usage.cpu_s.max(0.0);
    }

    fn cpu(&self) -> f64 {
        *self
            .spent
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Forgets the CPU charged since the meter read `spent`.
    fn reset(&self, spent: f64) {
        *self
            .spent
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = spent;
    }

    /// A failed build of `product` that never started, whose output says why the meter did
    /// not build it.
    fn refuse(&self, product: &str) -> BuildResult {
        let output = self
            .outputs
            .join(format!("stale-gate-{}-{product}.txt", std::process::id()));
        // Only a product that was current when the gate planned its builds can have had its
        // inputs change since. On 2026-12-17 every refusal said that the product's inputs
        // changed during the gate, and three landings that touched none of them failed.
        let why = if self.current.contains(product) {
            format!(
                "{product} was current when the gate planned its builds and is not current now; \
                 its inputs may have changed during the gate. Run the gate again."
            )
        } else {
            format!(
                "the gate planned no build of {product}, so the checks that need it are left to \
                 tip verification."
            )
        };
        let reason = format!("{}{why}", crate::build::NOT_STARTED);
        if let Err(error) =
            std::fs::create_dir_all(&self.outputs).and_then(|()| std::fs::write(&output, &reason))
        {
            eprintln!("{reason} {error}");
        }
        self.refused
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert((product.to_owned(), output.clone()));
        BuildResult::Failed {
            output,
            usage: Usage::default(),
        }
    }

    fn approved(&self, product: &str, packages: &[String]) -> bool {
        !self.sealed.load(Ordering::Relaxed)
            && (self.whole.contains(product)
                || self.packages.get(product).is_some_and(|edited| {
                    !packages.is_empty() && packages.iter().all(|name| edited.contains(name))
                }))
    }

    /// Running tests by priority can split a listing into groups with different Cargo
    /// features. Keep the test filter and use the gate's full group if its features
    /// still match the workspace and the build is current on this tree.
    fn covering_group(
        &self,
        tree: &TreeId,
        product: &str,
        packages: &[String],
    ) -> Option<Vec<String>> {
        let group = self.packages.get(product)?;
        if packages.is_empty()
            || packages.len() >= group.len()
            || !self.test_products.contains(product)
            || !packages.iter().all(|p| group.contains(p))
        {
            return None;
        }
        let selected = self.builds.selected(tree, product, group);
        (selected.len() == group.len()
            && group.iter().all(|p| selected.contains(p))
            && self.builds.current(tree, product, &selected))
        .then_some(selected)
    }

    fn run_build(
        &self,
        tree: &TreeId,
        product: &str,
        packages: &[String],
        who: Option<&BuildFor>,
    ) -> BuildResult {
        let approved = self.approved(product, packages);
        if (!approved || self.test_products.contains(product))
            && self.current(tree, product, packages)
        {
            return BuildResult::Current;
        }
        // A planning proof can expire. Leave optional checks with stale
        // products to tip verification instead of starting another build.
        if !approved {
            return self.refuse(product);
        }
        let result = match who {
            Some(who) => self.builds.ensure_for(tree, product, packages, who),
            None => self.builds.ensure(tree, product, packages),
        };
        if let BuildResult::Built { usage, .. } | BuildResult::Failed { usage, .. } = &result {
            self.charge(usage);
        }
        result
    }
}

impl Builds for Meter {
    fn stage_pending(
        &self,
        tree: &TreeId,
        requests: &[(String, Vec<String>, BuildFor)],
    ) -> PendingGuard {
        // A mandatory build must never pull an optional package into Cargo.
        let approved: Vec<_> = requests
            .iter()
            .filter(|(product, packages, _)| self.approved(product, packages))
            .cloned()
            .collect();
        self.builds.stage_pending(tree, &approved)
    }

    fn ensure(&self, tree: &TreeId, product: &str, packages: &[String]) -> BuildResult {
        self.run_build(tree, product, packages, None)
    }
    fn ensure_for(
        &self,
        tree: &TreeId,
        product: &str,
        packages: &[String],
        who: &BuildFor,
    ) -> BuildResult {
        self.run_build(tree, product, packages, Some(who))
    }
    fn current(&self, tree: &TreeId, product: &str, packages: &[String]) -> bool {
        self.builds.current(tree, product, packages)
            || (self.covering_group(tree, product, packages).is_some()
                && self.builds.selected(tree, product, packages).is_empty())
    }
    fn selected(&self, tree: &TreeId, product: &str, packages: &[String]) -> Vec<String> {
        let selected = self.builds.selected(tree, product, packages);
        if selected.is_empty() {
            return self
                .covering_group(tree, product, packages)
                .unwrap_or_default();
        }
        selected
    }
    fn has_built(&self, tree: &TreeId, product: &str) -> bool {
        self.builds.has_built(tree, product)
    }
}

impl Launcher for Meter {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        let result = self.launcher.run(spec);
        self.charge(&result.usage);
        result
    }
    fn run_with_output(&self, spec: &CommandSpec, output: &dyn Fn(&Path)) -> RunResult {
        let result = self.launcher.run_with_output(spec, output);
        self.charge(&result.usage);
        result
    }
    fn run_until(&self, spec: &CommandSpec, cancelled: &(dyn Fn() -> bool + Sync)) -> RunResult {
        let result = self.launcher.run_until(spec, cancelled);
        self.charge(&result.usage);
        result
    }
    fn run_until_yielding(
        &self,
        spec: &CommandSpec,
        held: &dyn Yields,
        cancelled: &(dyn Fn() -> bool + Sync),
    ) -> RunResult {
        let result = self.launcher.run_until_yielding(spec, held, cancelled);
        self.charge(&result.usage);
        result
    }
    fn cores_wanted(&self) -> bool {
        self.launcher.cores_wanted()
    }
}

impl Prices {
    pub(in crate::checks) fn new(
        checks: &Checks,
        ctx: &Context,
        tree: &OpenTree,
        among: &[(&str, &Family)],
        changes: &GateChanges<'_>,
        catches: &plan::GateCatches,
        options: &RunOptions,
    ) -> Option<Self> {
        if !ctx.config.gate.zero_extra_builds {
            return None;
        }
        let mut products = BTreeSet::new();
        let mut whole = BTreeSet::new();
        let mut packages = BTreeMap::new();
        let mut scopes = BTreeMap::new();
        let mut families = BTreeMap::new();
        let mut compiling_adapters = BTreeSet::new();
        let mut optional_builds = BTreeSet::new();
        let edited = edited_packages(changes.paths, &tree.graph);
        for &(name, family) in among {
            let all = family
                .needs
                .iter()
                .chain(family.list_needs.iter().flatten());
            products.extend(all.clone().cloned());
            families.insert(name.to_owned(), all.clone().cloned().collect());
            let repair_checks: Vec<&CheckName> = catches
                .regressions
                .iter()
                .filter(|(c, t)| c.family() == name && Some(*t) == options.ticket.as_ref())
                .map(|(c, _)| c)
                .collect();
            let repair = !repair_checks.is_empty();
            // A family that lists checks from a file the change edits, and must run those
            // checks in the gate, builds what it needs as the always set does.
            // So does a family whose rules the change edits, for its rule sample, and one with
            // checks the change forces by name.
            let own = family.forces_builds(changes.paths) || changes.rules.contains_key(name);
            let always = family.always_for(changes.paths) && !family.scheduled(&ctx.config);
            if always
                && !own
                && !repair
                && family.gate_edited_packages
                && let Some((product, selected)) =
                    scoped_always_product(checks, ctx, tree, name, family, changes.paths)
            {
                whole.extend(all.filter(|need| **need != product).cloned());
                merge_packages(&mut packages, product, selected);
                continue;
            }
            if (family.always_for(changes.paths) || own) && !family.scheduled(&ctx.config) {
                whole.extend(all.cloned());
                continue;
            }
            if repair {
                let listing = family.list_needs.as_ref().unwrap_or(&family.needs);
                if let Some(selected) =
                    scoped_repair_packages(checks, ctx, tree, name, family, &edited, &repair_checks)
                {
                    add_scoped_packages(&mut scopes, &mut packages, name, listing, &selected);
                    whole.extend(all.filter(|need| !listing.contains(need)).cloned());
                } else {
                    whole.extend(all.cloned());
                }
                continue;
            }
            if family.builds {
                // A build check can compile inside its adapter even if its
                // only declared product is the interpreter used to run it.
                optional_builds.insert(name.to_owned());
            }
            if family.compiles_in_adapter {
                compiling_adapters.insert(name.to_owned());
                continue;
            }
            let listing = family.list_needs.as_ref().unwrap_or(&family.needs);
            if Checks::lists_packages(family)
                && let Some(product) = listing.first()
                && let Some(declared) = checks.settings.manifest.products.get(product)
            {
                let touched = listed_members(tree, declared, &edited, family);
                if family.lists_none_of(&touched, &tree.graph) {
                    // Kept in scope so the family is not listed whole, but nothing is built.
                    scopes.insert(name.to_owned(), touched);
                } else if !touched.is_empty() {
                    let selected = ctx.builds.selected(&tree.id, product, &touched);
                    if selected.is_empty() {
                        whole.extend(listing.iter().cloned());
                    } else {
                        add_scoped_packages(&mut scopes, &mut packages, name, listing, &selected);
                    }
                }
            }
        }
        let current = products
            .difference(&whole)
            .filter(|product| ctx.builds.current(&tree.id, product, &[]))
            .cloned()
            .collect();
        let meter = Arc::new(Meter::new(checks, ctx, whole, packages, current));
        let mut ctx = ctx.clone();
        ctx.builds = meter.clone();
        ctx.launcher = meter.clone();
        Some(Self {
            ctx,
            scopes,
            meter,
            families,
            compiling_adapters,
            optional_builds,
        })
    }

    pub(in crate::checks) fn defer_listing(&self, name: &str, family: &Family) -> bool {
        let needs = family.list_needs.as_ref().unwrap_or(&family.needs);
        self.compiling_adapters.contains(name)
            || !self.scopes.contains_key(name)
                && needs.iter().any(|need| {
                    !self.meter.whole.contains(need) && !self.meter.current.contains(need)
                })
    }

    /// Leaves to tip verification each family whose listing failed only because the meter
    /// refused to build a product for it, and drops those refusals from the run's faults. The
    /// gate decides which families to list from what was current when it priced the landing
    /// ([`Self::defer_listing`]); a product can stop being current before a listing asks for
    /// it, and the gate then builds nothing it did not plan to, so the family is cold.
    pub(in crate::checks) fn defer_refused(&self, run: &mut CheckRun) {
        let refused = self
            .meter
            .refused
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        if refused.is_empty() {
            return;
        }
        run.build_failures
            .retain(|failure| !refused.contains(failure));
        // A product that also failed a build the gate did start is a fault of the change.
        let deferred = |product: &String| {
            refused.iter().any(|(p, _)| p == product)
                && !run.build_failures.iter().any(|(p, _)| p == product)
        };
        let (cold, failed): (Vec<_>, Vec<_>) = std::mem::take(&mut run.listing_build_failures)
            .into_iter()
            .partition(|failure| deferred(&failure.product));
        run.listing_build_failures = failed;
        for failure in cold {
            if !run.cold_families.contains(&failure.family) {
                run.cold_families.push(failure.family);
            }
        }
    }

    pub(in crate::checks) fn plan(
        &self,
        view: &mut plan::GateView,
        prepared: &[Prepared],
        hits: &[Option<CachedResult>],
        done: &BTreeSet<CheckName>,
    ) {
        let mut allowance = Allowance {
            total_cpu_s: self.ctx.config.gate.total_cpu_minutes as f64 * 60.0,
            spent_cpu_s: self.meter.cpu(),
            mandatory: self
                .meter
                .whole
                .iter()
                .chain(self.meter.packages.keys())
                .cloned()
                .collect(),
            current: self.meter.current.clone(),
            finished: done.clone(),
            ..Allowance::default()
        };
        let mut foreign = BTreeSet::new();
        for (item, hit) in prepared.iter().flat_map(|p| &p.keyed).zip(hits) {
            if hit
                .as_ref()
                .is_some_and(|h| h.outcome == Outcome::Fail && h.machine != self.ctx.machine)
            {
                foreign.insert(item.listed.check.clone());
            }
            let name = &item.listed.check;
            if self.compiling_adapters.contains(name.family())
                || self.optional_builds.contains(name.family())
                || self.families.get(name.family()).is_some_and(|needs| {
                    needs.iter().any(|need| {
                        !self.meter.whole.contains(need)
                            && !self.meter.current.contains(need)
                            && self.meter.packages.get(need).is_some_and(|packages| {
                                item.listed
                                    .package
                                    .as_ref()
                                    .is_none_or(|package| !packages.contains(package))
                            })
                    })
                })
            {
                allowance.outside.insert(name.clone());
            }
        }
        for check in &mut view.checks {
            if foreign.contains(&check.check) {
                check.cached = false;
            }
        }
        view.allowance = Some(allowance);
    }

    pub(in crate::checks) fn filter_catches(
        &self,
        checks: &Checks,
        view: &mut plan::GateView,
        prepared: &[Prepared],
        run: &CheckRun,
    ) {
        let listed: BTreeSet<_> = prepared.iter().map(|p| p.family.as_str()).collect();
        let eligible: BTreeSet<_> = view.checks.iter().map(|p| &p.check).collect();
        // The view knows which checks of the listed families are switched off. The other
        // families' catches are asked about by name, because a family's whole record can take
        // longer to read than the rest of the gate. On 2026-12-23 the gate read all of
        // `client-interface`, some 42 pages of 18 seconds each on a machine other than the
        // hub's, to learn this about a few checks, and that took 5 to 13 minutes of each gate.
        let unlisted: BTreeSet<CheckName> = view
            .recent_product_catches
            .iter()
            .flatten()
            .filter(|name| {
                self.families.contains_key(name.family()) && !listed.contains(name.family())
            })
            .cloned()
            .collect();
        let mut off = view.off.clone();
        if !unlisted.is_empty() {
            match checks.history.states(&unlisted) {
                Ok(states) => off.extend(
                    states
                        .into_iter()
                        .filter(|(_, state)| *state == CheckState::Off)
                        .map(|(name, _)| name),
                ),
                Err(error) => {
                    eprintln!("ignite: cannot read which recent catches are off: {error}");
                }
            }
        }
        // A partial listing can omit a check outside its scope. Only a full listing
        // can establish that an unlisted check is gone.
        for group in &mut view.recent_product_catches {
            group.retain(|name| {
                self.families.contains_key(name.family())
                    && !off.contains(name)
                    && !run.unaffected.contains(name)
                    && (!run.authoritative_listings.contains_key(name.family())
                        || eligible.contains(name))
            });
        }
    }

    pub(in crate::checks) fn describe(&self, plan: &mut GatePlan, run: &CheckRun) {
        let refused: BTreeSet<String> = self
            .meter
            .refused
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .map(|(product, _)| product.clone())
            .collect();
        if let Some(price) = &mut plan.pricing {
            for name in &run.cold_families {
                if let Some(products) = self.families.get(name) {
                    price.deferred_products.extend(
                        products
                            .iter()
                            .filter(|p| {
                                !self.meter.whole.contains(*p)
                                    && (!self.meter.current.contains(*p) || refused.contains(*p))
                            })
                            .cloned(),
                    );
                }
            }
        }
    }

    // Listing and mandatory builds may have cost more than their estimate.
    // Reprice each batch before starting it. A cached pass in an always
    // family may have made the family's supposed mandatory build unnecessary.
    fn fit(
        &self,
        tree: &OpenTree,
        view: &plan::GateView,
        plan: &mut GatePlan,
        families: &mut Vec<(String, Vec<Item>)>,
        recent: bool,
    ) -> BTreeSet<CheckName> {
        let mut skipped = BTreeSet::new();
        let Some(price) = &mut plan.pricing else {
            return skipped;
        };
        let rate = BILLIONS_PER_CPU_SECOND;
        let mut spare = (price.limit_cpu_s - self.meter.cpu()) * rate - plan.paid_cost;
        if recent {
            spare = spare.min(60.0 * rate);
        }
        let costs: BTreeMap<_, _> = plan
            .run
            .iter()
            .map(|item| (&item.check, item.cost))
            .collect();
        let startup: BTreeMap<_, _> = view
            .checks
            .iter()
            .map(|item| (item.check.family(), item.family_startup.billions(rate)))
            .collect();
        let needs: BTreeMap<_, _> = view
            .checks
            .iter()
            // Direct tests ran in the always set. Their shorter product list
            // cannot authorize an optional batch that needs the full wrapper.
            .filter(|item| !item.always)
            .map(|item| (item.check.family(), &item.needs))
            .collect();
        for (name, items) in families.iter_mut() {
            let mut opening = startup.get(name.as_str()).copied().unwrap_or_default();
            let before = spare;
            items.retain(|(key, _)| {
                let check = &key.listed.check;
                let cost = opening + costs.get(check).copied().unwrap_or_default();
                if cost > spare {
                    skipped.insert(check.clone());
                    return false;
                }
                opening = 0.0;
                spare -= cost;
                true
            });
            if items.is_empty() {
                continue;
            }
            let packages: BTreeSet<_> = items
                .iter()
                .filter_map(|(k, _)| k.listed.package.clone())
                .collect();
            let packages: Vec<_> = packages.into_iter().collect();
            let missing: Vec<_> = needs
                .get(name.as_str())
                .into_iter()
                .flat_map(|products| products.iter())
                .filter(|product| !self.meter.current(&tree.id, product, &packages))
                .cloned()
                .collect();
            if !missing.is_empty() {
                spare = before;
                price.deferred_products.extend(missing);
                skipped.extend(items.drain(..).map(|(k, _)| k.key.check));
            }
        }
        families.retain(|(_, items)| !items.is_empty());
        skipped
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn execute(
        &self,
        checks: &Checks,
        tree: &OpenTree,
        families: Vec<(String, Vec<Item>)>,
        options: &RunOptions,
        run: &mut CheckRun,
        plan: &mut GatePlan,
        view: &plan::GateView,
    ) {
        self.describe(plan, run);
        let ranks: BTreeMap<_, _> = plan
            .run
            .iter()
            .map(|p| {
                let priority = match p.why {
                    Why::Always | Why::Fixes | Why::DeletedInput => 0,
                    Why::Edited => 1,
                    Why::RuleChanged => 2,
                    Why::InputsChanged | Why::DigestChanged => 3,
                    Why::RecentProductCatch => 4,
                    Why::Scored => 5,
                };
                (p.check.clone(), priority)
            })
            .collect();
        let mut groups: BTreeMap<u8, Vec<_>> = BTreeMap::new();
        for (name, items) in families {
            let mut parts: BTreeMap<u8, Vec<_>> = BTreeMap::new();
            for item in items {
                let rank = ranks.get(&item.0.listed.check).copied().unwrap_or_default();
                parts.entry(rank).or_default().push(item);
            }
            for (rank, part) in parts {
                groups.entry(rank).or_default().push((name.clone(), part));
            }
        }
        let mut skipped = BTreeSet::new();
        let grace = Grace::for_gate(&self.ctx, tree);
        for (rank, mut families) in groups {
            if rank >= 3 {
                self.meter.sealed.store(true, Ordering::Relaxed);
                let cut = self.fit(tree, view, plan, &mut families, rank == 4);
                skipped.extend(cut);
            }
            let before = self.meter.cpu();
            checks.run_families_within(&self.ctx, tree, families, options, run, &grace);
            if rank == 2 {
                // The change's CPU limit does not count its rule sample, or no check chosen by
                // score would run after it.
                self.meter.reset(before);
            }
            // After a confirmed failure the later ranks run what the grace allows, and what it
            // does not is counted as skipped.
            if !run.passed()
                && !grace.began()
                && (self.ctx.config.gate.streaming() || options.verb != "check")
            {
                break;
            }
        }
        if let Some(price) = &mut plan.pricing {
            price.measured_cpu_s = self.meter.cpu();
            price.overrun |= price.measured_cpu_s > price.limit_cpu_s;
            if !skipped.is_empty() {
                let paid: BTreeSet<_> = run.outcomes.iter().map(|(name, _)| name.clone()).collect();
                price.displaced_catches.extend(
                    view.recent_product_catches
                        .iter()
                        .filter(|group| group.is_disjoint(&paid))
                        .filter_map(|group| group.intersection(&skipped).next().cloned()),
                );
                price.displaced_catches.sort();
                price.displaced_catches.dedup();
                plan.run.retain(|item| {
                    if !skipped.contains(&item.check) {
                        return true;
                    }
                    plan.past_budget.push(ignite_core::gate::Left {
                        check: item.check.clone(),
                        score: item.score.unwrap_or_default(),
                        cost: item.cost,
                    });
                    false
                });
            }
        }
    }
}

pub(in crate::checks) fn lines(plan: &GatePlan) -> Vec<(String, String)> {
    let Some(price) = &plan.pricing else {
        return Vec::new();
    };
    let mut lines = vec![(
        "gate-cpu".into(),
        format!(
            "{:.1} CPU s used, {:.1} CPU s estimated, {:.1} CPU s allowed",
            price.measured_cpu_s, price.estimated_cpu_s, price.limit_cpu_s
        ),
    )];
    if price.overrun {
        lines.push(("warning".into(),"The gate exceeded its CPU budget. Narrow the forced family trigger or supply a smaller witness.".into()));
    }
    if !price.deferred_products.is_empty() {
        lines.push((
            "deferred".into(),
            format!(
                "products {}",
                price
                    .deferred_products
                    .iter()
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        ));
    }
    for check in price.nightly.iter().take(10) {
        lines.push((
            "displaced".into(),
            format!("{check} to nightly by the {} CPU share", check.family()),
        ));
    }
    if price.nightly.len() > 10 {
        lines.push((
            "displaced".into(),
            format!("{} more checks to nightly", price.nightly.len() - 10),
        ));
    }
    let names: BTreeSet<_> = plan
        .cold
        .iter()
        .chain(&plan.past_budget)
        .filter(|p| price.nightly.binary_search(&p.check).is_err())
        .map(|p| p.check.as_str())
        .chain(price.displaced_catches.iter().map(CheckName::as_str))
        .collect();
    if !names.is_empty() {
        lines.push((
            "deferred".into(),
            format!(
                "{} checks for the candidate including {}",
                names.len(),
                names.iter().copied().collect::<Vec<_>>().join(", ")
            ),
        ));
    }
    lines
}

/// Keep an earlier choice chargeable on a retry, but a result that was
/// already cached before this change has never spent this change's budget.
pub(super) fn choices(
    plan: &GatePlan,
    memory: &crate::checks::spent::GateMemory<'_>,
    changed: &[String],
) -> BTreeSet<CheckName> {
    if plan.pricing.is_none() {
        return plan
            .run
            .iter()
            .chain(&plan.cached)
            .filter(|p| p.why == Why::Scored)
            .map(|p| p.check.clone())
            .collect();
    }
    let paid = memory.paid(changed);
    plan.run
        .iter()
        .chain(plan.cached.iter().filter(|p| paid.contains(&p.check)))
        .map(|p| p.check.clone())
        .collect()
}
