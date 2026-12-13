//! A gate's build permissions apply to listing as well as execution. The same
//! meter observes each command, including retries, and only the owner's build CPU.

use super::{BTreeMap, BTreeSet, CachedResult, CheckName, CheckRun, Checks, Context, Family, GateChanges, GatePlan, Item, OpenTree, Outcome, Prepared, RunOptions, TreeId, plan};
use ignite_core::gate::{Allowance, Why};
use ignite_core::inputs::{self, Area};
use ignite_core::protocol::Usage;
use ignite_core::traits::{BuildFor, BuildResult, Builds, CommandSpec, Launcher, RunResult};
use std::path::Path;
use std::sync::{Arc, Mutex};

pub(in crate::checks) struct Prices {
    pub(in crate::checks) ctx: Context,
    pub(in crate::checks) scopes: BTreeMap<String, Vec<String>>,
    meter: Arc<Meter>,
    families: BTreeMap<String,Vec<String>>,
}

struct Meter {
    builds: Arc<dyn Builds>,
    launcher: Arc<dyn Launcher>,
    spent: Mutex<f64>,
    whole: BTreeSet<String>,
    packages: BTreeMap<String, Vec<String>>,
    current: BTreeSet<String>,
}

impl Meter {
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

    fn run_build(
        &self,
        tree: &TreeId,
        product: &str,
        packages: &[String],
        who: Option<&BuildFor>,
    ) -> BuildResult {
        if !self.whole.contains(product) {
            let approved = self.packages.get(product).is_some_and(|edited| {
                !packages.is_empty() && packages.iter().all(|name| edited.contains(name))
            });
            if !approved {
                // The planning proof can expire if inputs change. Never turn an
                // optional request into a build while serving the checks.
                return if self.builds.current(tree, product, packages) {
                    BuildResult::Current
                } else {
                    BuildResult::Failed {
                        output: "product inputs changed after planning".into(),
                        usage: Usage::default(),
                    }
                };
            }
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
    }
    fn selected(&self, tree: &TreeId, product: &str, packages: &[String]) -> Vec<String> {
        self.builds.selected(tree, product, packages)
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
        let edited: BTreeSet<_> = changes
            .paths
            .iter()
            .filter_map(|path| match inputs::area(path, &tree.graph) {
                Area::Package(name) => Some(name),
                _ => None,
            })
            .collect();
        for &(name, family) in among {
            let all = family
                .needs
                .iter()
                .chain(family.list_needs.iter().flatten());
            products.extend(all.clone().cloned());
            families.insert(name.to_owned(),all.clone().cloned().collect());
            let repair = catches.regressions.iter().any(|(check, ticket)| {
                check.family() == name && Some(ticket) == options.ticket.as_ref()
            });
            if family.always_for(changes.paths) || repair {
                whole.extend(all.cloned());
                continue;
            }
            if Checks::lists_packages(family)
                && let Some(product) = family.needs.first()
                && let Some(declared) = checks.settings.manifest.products.get(product)
            {
                let dir = declared.dir.as_deref().unwrap_or("");
                let touched: Vec<_> = tree
                    .graph
                    .dir_packages(dir)
                    .members
                    .iter()
                    .filter(|p| edited.contains(&p.name) && !declared.exclude.contains(&p.name))
                    .map(|p| p.name.clone())
                    .collect();
                if !touched.is_empty() {
                    let selected = ctx.builds.selected(&tree.id, product, &touched);
                    if selected.is_empty() {
                        whole.extend(all.cloned());
                    } else {
                        scopes.insert(name.to_owned(), selected.clone());
                        for need in all {
                            packages.insert(need.clone(), selected.clone());
                        }
                    }
                }
            }
        }
        let current = products
            .difference(&whole)
            .filter(|product| ctx.builds.current(&tree.id, product, &[]))
            .cloned()
            .collect();
        let meter = Arc::new(Meter {
            builds: ctx.builds.clone(),
            launcher: ctx.launcher.clone(),
            spent: Mutex::default(),
            whole,
            packages,
            current,
        });
        let mut ctx = ctx.clone();
        ctx.builds = meter.clone();
        ctx.launcher = meter.clone();
        Some(Self {
            ctx,
            scopes,
            meter,
            families,
        })
    }

    pub(in crate::checks) fn defer_listing(&self, name: &str, family: &Family) -> bool {
        let needs = family.list_needs.as_ref().unwrap_or(&family.needs);
        !self.scopes.contains_key(name)
            && needs
                .iter()
                .any(|need| !self.meter.whole.contains(need) && !self.meter.current.contains(need))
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
            if self.families.get(name.family()).is_some_and(|needs| needs.iter().any(|need| {
                !self.meter.whole.contains(need) && !self.meter.current.contains(need) &&
                self.meter.packages.get(need).is_some_and(|packages| {
                    item.listed.package.as_ref().is_none_or(|package| !packages.contains(package))
                })
            })) {
                allowance.outside.insert(name.clone());
            }
        }
        for check in &mut view.checks {
            if foreign.contains(&check.check) {
                check.cached = false;
            }

        }
        let listed:BTreeSet<_>=prepared.iter().map(|p|p.family.as_str()).collect();
        let eligible:BTreeSet<_>=view.checks.iter().map(|p|&p.check).collect();
        for group in &mut view.recent_product_catches {
            group.retain(|name| self.families.contains_key(name.family()) && (
                !listed.contains(name.family()) || self.scopes.contains_key(name.family()) || eligible.contains(name)));
        }
        view.allowance = Some(allowance);
    }

    pub(in crate::checks) fn describe(&self, plan:&mut GatePlan,run:&CheckRun) {
        if let Some(price)=&mut plan.pricing {
            for name in &run.cold_families {
                if let Some(products)=self.families.get(name) {
                    price.deferred_products.extend(products.iter().filter(|p|!self.meter.current.contains(*p) && !self.meter.whole.contains(*p)).cloned());
                }
            }
        }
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
        self.describe(plan,run);
        let ranks: BTreeMap<_, _> = plan
            .run
            .iter()
            .map(|p| {
                let priority = match p.why {
                    Why::Always | Why::Fixes | Why::DeletedInput => 0,
                    Why::Edited => 1,
                    Why::InputsChanged | Why::DigestChanged => 2,
                    Why::RecentProductCatch => 3,
                    Why::Scored => 4,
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
        for (rank, families) in groups {
            if rank >= 2 && self.meter.cpu() >= self.ctx.config.gate.total_cpu_minutes as f64 * 60.0
            {
                skipped.extend(
                    families
                        .into_iter()
                        .flat_map(|(_, items)| items.into_iter().map(|(key, _)| key.listed.check)),
                );
                continue;
            }
            checks.run_families(&self.ctx, tree, families, options, run);
            if !run.passed() && options.verb != "check" {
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
                        .filter(|group| group.is_disjoint(&paid) && !group.is_disjoint(&skipped))
                        .filter_map(|group| group.first().cloned()),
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
    let names: BTreeSet<_> = plan
        .cold
        .iter()
        .chain(&plan.past_budget)
        .map(|p| p.check.as_str())
        .chain(price.displaced_catches.iter().map(CheckName::as_str))
        .collect();
    if !names.is_empty() {
        lines.push((
            "deferred".into(),
            format!(
                "{} checks for the candidate including {}",
                names.len(),
                names
                    .iter()
                    .copied()
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        ));
    }
    lines
}
