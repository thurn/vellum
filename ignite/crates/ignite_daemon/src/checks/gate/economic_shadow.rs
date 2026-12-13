//! Compare the actual discretionary checks with a CPU-based ranking.
//! This runs after the gate. It has no access to the dispatch, cache or
//! result writers. A product catch is a distinct repaired defect, so two
//! witnesses for one close cannot both claim the avoided cost.

use super::{BTreeMap, BTreeSet, CheckName, CheckRun, Context, GatePlan, plan::GateView};
use ignite_core::gate::Why;
use ignite_core::score::{BILLIONS_PER_CPU_SECOND, PRIOR_RUNS};

const TOP: usize = 8;

#[derive(Default)]
struct Cost {
    builds: BTreeMap<String, f64>,
    discovery: BTreeMap<String, f64>,
    started: BTreeSet<String>,
    paid: BTreeSet<String>,
    credited: BTreeSet<usize>,
}

struct OptionCost<'a> {
    name: &'a CheckName,
    products: &'a [String],
    episodes: Vec<usize>,
    runs: u32,
    execution: f64,
    startup: f64,
    failure: f64,
}

#[derive(Debug)]
struct Price {
    score: f64,
    probability: f64,
    discovery: f64,
    build: f64,
    startup: f64,
    triage: f64,
}

impl Cost {
    fn price(&self, c: &OptionCost<'_>, avoided: f64) -> Price {
        let family = c.name.family();
        let fresh = !self.started.contains(family);
        let discovery = if fresh {
            self.discovery.get(family).copied().unwrap_or_default()
        } else {
            0.
        };
        let startup = if fresh { c.startup } else { 0. };
        let build = c
            .products
            .iter()
            .filter(|p| !self.paid.contains(*p))
            .filter_map(|p| self.builds.get(p))
            .sum::<f64>();
        let distinct = c
            .episodes
            .iter()
            .filter(|key| !self.credited.contains(*key))
            .count();
        let probability = (f64::from(u32::try_from(distinct).unwrap_or(u32::MAX))
            / (f64::from(c.runs) + PRIOR_RUNS))
            .min(1.);
        // Estimate the extra CPU of one isolated reproducer on failure.
        let triage = c.failure * (c.execution + c.startup);
        let extra = discovery + startup + build + c.execution + triage;
        Price {
            score: probability * avoided / extra.max(1e-6),
            probability,
            discovery,
            build,
            startup,
            triage,
        }
    }

    fn choose(&mut self, c: &OptionCost<'_>) {
        self.paid.extend(c.products.iter().cloned());
        self.started.insert(c.name.family().to_owned());
        self.credited.extend(c.episodes.iter().copied());
    }

    fn rank<'a>(
        &mut self,
        choices: &'a [OptionCost<'a>],
        avoided: f64,
    ) -> Vec<(&'a OptionCost<'a>, Price)> {
        let mut order = Vec::new();
        for _ in 0..TOP {
            let best = choices
                .iter()
                .map(|c| (c, self.price(c, avoided)))
                .filter(|(_, p)| p.score > 0.)
                .max_by(|(a, l), (b, r)| {
                    l.score.total_cmp(&r.score).then_with(|| b.name.cmp(a.name))
                });
            let Some((c, price)) = best else { break };
            self.choose(c);
            order.push((c, price));
        }
        order
    }
}

pub(super) fn log(ctx: &Context, run: &CheckRun, view: &GateView, plan: &GatePlan) {
    if !ctx.config.pool.adaptive_dispatch {
        return;
    }
    let mut cost = Cost::default();
    for build in &run.builds {
        *cost.builds.entry(build.product.clone()).or_default() += build.cpu_s;
    }
    for listing in &run.listings {
        *cost.discovery.entry(listing.family.clone()).or_default() += listing.cpu_s;
    }
    // Repairing a candidate means at least one more gate. Its replay
    // cost is estimated here from the current gate and observed builds.
    let avoided = cost.builds.values().sum::<f64>()
        + cost.discovery.values().sum::<f64>()
        + (plan.scored_cost + plan.forced_cost) / BILLIONS_PER_CPU_SECOND;
    let mut episodes = BTreeMap::<&CheckName, Vec<usize>>::new();
    for (i, group) in view.recent_product_catches.iter().enumerate() {
        for name in group {
            episodes.entry(name).or_default().push(i);
        }
    }
    for cached in &plan.cached {
        if let Some(covered) = episodes.get(&cached.check) {
            cost.credited.extend(covered);
        }
    }
    let selected: BTreeMap<_, _> = plan.run.iter().map(|p| (&p.check, &p.why)).collect();
    let mut choices = Vec::new();
    let mut unknown = 0;
    for check in &view.checks {
        let name = &check.check;
        if selected
            .get(name)
            .is_some_and(|why| !matches!(why, Why::Scored | Why::RecentProductCatch))
        {
            cost.paid.extend(check.needs.iter().cloned());
            cost.started.insert(name.family().to_owned());
            if let Some(covered) = episodes.get(name) {
                cost.credited.extend(covered);
            }
            continue;
        }
        let Some(keys) = episodes.get(name) else {
            continue;
        };
        if check.cached || check.held || check.regression.is_some() {
            continue;
        }
        if check
            .needs
            .iter()
            .any(|p| view.unbuilt.contains(p) && !cost.builds.contains_key(p))
        {
            unknown += 1;
            continue;
        }
        let h = check.history.as_ref();
        let runs = h
            .into_iter()
            .flat_map(|h| h.areas.values())
            .map(|r| r.runs)
            .max()
            .unwrap_or_default();
        let execution = h
            .map_or(check.family_median_cost, |h| h.median_cost)
            .billions(BILLIONS_PER_CPU_SECOND)
            / BILLIONS_PER_CPU_SECOND;
        let startup =
            check.family_startup.billions(BILLIONS_PER_CPU_SECOND) / BILLIONS_PER_CPU_SECOND;
        choices.push(OptionCost {
            name,
            products: &check.needs,
            episodes: keys.clone(),
            runs,
            execution,
            startup,
            failure: check.family_rate.clamp(0., 1.),
        });
    }
    let ranked = cost.rank(&choices, avoided);
    eprintln!(
        "ignite economic shadow {} witnesses, {unknown} unknown build costs, {avoided:.3} CPU seconds per replay",
        choices.len()
    );
    for (c, p) in ranked {
        eprintln!(
            "ignite economic shadow {} score={:.7} distinct={:.6} discovery={:.4} build={:.4} startup={:.4} execute={:.4} triage={:.4} selected={}",
            c.name,
            p.score,
            p.probability,
            p.discovery,
            p.build,
            p.startup,
            c.execution,
            p.triage,
            selected.contains_key(c.name)
        );
    }
}

#[test]
fn shared_build_and_startup_are_charged_once_and_a_second_witness_earns_nothing() {
    let mut costs = Cost::default();
    costs.builds.insert("compiler".into(), 10.);
    costs.discovery.insert("suite".into(), 3.);
    let names = ["suite:a", "suite:b", "suite:twin", "other:c"].map(|n| CheckName::new(n).unwrap());
    let products = vec!["compiler".to_string()];
    let rows = names
        .iter()
        .enumerate()
        .map(|(i, name)| OptionCost {
            name,
            products: if i == 3 { &[] } else { &products },
            episodes: if i == 0 {
                vec![0, 1, 2, 3]
            } else {
                vec![[0, 4, 0, 5][i]]
            },
            runs: 20,
            execution: if i == 3 { 5. } else { 1. },
            startup: 1.,
            failure: 0.25,
        })
        .collect::<Vec<_>>();
    let order = costs.rank(&rows, 100.);
    assert_eq!(
        order.iter().map(|(c, _)| c.name).collect::<Vec<_>>(),
        [&names[0], &names[1], &names[3]]
    );
    assert!((order[0].1.score - 10. / 15.5).abs() < 1e-8);
    assert!((order[1].1.score - 2.5 / 1.5).abs() < 1e-8);
}
