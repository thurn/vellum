//! Only a mandatory build or a matching input hash makes a product free.
//! A fresh cache hit consumes neither a build nor check CPU. The gate records
//! a witness for each recent fix it cannot cover, including unlisted families.

use super::{
    BTreeSet, Budget, CheckName, GateCheck, GateInput, GatePlan, Left, Planned, Why, choose, cost,
    left_held, startups, unit, units,
};

static NO_PAYMENT: BTreeSet<CheckName> = BTreeSet::new();

/// Product eligibility and measured charges at the start of this selection.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Allowance {
    pub total_cpu_s: f64,
    pub spent_cpu_s: f64,
    pub mandatory: BTreeSet<String>,
    pub current: BTreeSet<String>,
    /// A mandatory subset of a workspace does not cover another package.
    pub outside: BTreeSet<CheckName>,
    /// Checks already charged to measured CPU by the prepass or a prior stage.
    pub finished: BTreeSet<CheckName>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pricing {
    pub limit_cpu_s: f64,
    pub measured_cpu_s: f64,
    pub estimated_cpu_s: f64,
    pub deferred_products: BTreeSet<String>,
    pub nightly: Vec<CheckName>,
    pub displaced_catches: Vec<CheckName>,
    pub overrun: bool,
}

impl Allowance {
    fn available(&self, check: &GateCheck) -> bool {
        !self.outside.contains(&check.check)
            && check
                .needs
                .iter()
                .all(|need| self.mandatory.contains(need) || self.current.contains(need))
    }
}

struct Choice<'a> {
    input: GateInput<'a>,
    allowance: &'a Allowance,
    plan: GatePlan,
    started: BTreeSet<&'a str>,
    remaining: f64,
    witnesses: f64,
    /// What the rule sample costs, which the change's CPU limit does not count.
    exempt: f64,
}

impl<'a> Choice<'a> {
    fn add(&mut self, check: &'a GateCheck, why: Why, forced: bool) {
        let name = &check.check;
        let cached = check.cached && why != Why::DeletedInput;
        let cost = cost(&self.input, check);
        let score = check.share.map_or_else(
            || unit(&self.input, vec![check]).score(),
            |share| share.value,
        );
        let left = || Left {
            check: name.clone(),
            score,
            cost,
        };
        let done = self.allowance.finished.contains(name);
        let recent = why == Why::RecentProductCatch;
        let startup = if self.started.contains(name.family()) {
            0.0
        } else {
            check
                .family_startup
                .billions(self.input.billions_per_cpu_second)
        };
        let charge = if cached || done { 0.0 } else { cost + startup };
        if !cached && !done && !self.allowance.available(check) {
            self.plan.cold.push(left());
            return;
        }
        if !forced
            && !cached
            && !done
            && (charge > self.remaining || (recent && charge > self.witnesses))
        {
            self.plan.past_budget.push(left());
            return;
        }
        let item = Planned {
            check: name.clone(),
            score: (why != Why::Always).then_some(score),
            why,
            cost,
        };
        if cached {
            self.plan.cached.push(item);
        } else {
            if item.why == Why::RuleChanged {
                self.exempt += charge;
            } else {
                self.remaining -= charge;
            }
            if recent {
                self.witnesses -= charge;
            }
            self.started.insert(name.family());
            if item.why == Why::Scored {
                self.plan.scored_cost += charge;
            } else {
                self.plan.forced_cost += charge;
            }
            self.plan.run.push(item);
        }
    }

    fn charge_retries(&mut self) {
        // A rerun of the same change cannot turn a prior choice into spare
        // budget by reading its pass from the cache.
        let mut paid_families = self.started.clone();
        for check in self.input.checks.iter().filter(|check| {
            check.cached
                && self.input.paid.contains(&check.check)
                && !self.allowance.finished.contains(&check.check)
        }) {
            let charge =
                cost(&self.input, check) + startups(&self.input, [check], &mut paid_families);
            self.plan.paid_cost += charge;
            self.remaining -= charge;
        }
    }
}

/// Whether something other than its family's share decides that the gate runs `check`.
fn outranks(input: &GateInput<'_>, check: &GateCheck) -> bool {
    check.always
        || check.edited
        || check.rule_changed
        || check.regression.is_some()
        || input.deleted_inputs.contains(&check.check)
}

/// Select forced work first, then checks of edited inputs, recent witnesses
/// and scored checks. This policy runs only on explicitly opted-in gates.
pub fn priced(input: &GateInput<'_>, budget: &Budget, allowance: &Allowance) -> GatePlan {
    let rate = input.billions_per_cpu_second;
    let mut choice = Choice {
        input: *input,
        allowance,
        plan: GatePlan::default(),
        started: BTreeSet::new(),
        remaining: (allowance.total_cpu_s - allowance.spent_cpu_s) * rate,
        witnesses: 60.0 * rate,
        exempt: 0.0,
    };
    let mut checks: Vec<_> = input.checks.iter().collect();
    checks.sort_by_key(|c| &c.check);
    let mut own = Vec::new();
    let mut edited = Vec::new();
    let mut scored = Vec::new();
    let mut held = Vec::new();
    let mut recent = Vec::new();
    let spill =
        crate::score::shares::overflow(checks.iter().copied(), |check| outranks(input, check));
    checks.sort_by(|a, b| {
        b.share
            .map_or(0., |s| s.value)
            .total_cmp(&a.share.map_or(0., |s| s.value))
    });
    for check in checks {
        let name = &check.check;
        let known = check
            .regression
            .as_ref()
            .is_some_and(|id| Some(id) != input.landing);
        if known && !check.edited {
            choice
                .plan
                .known_failing
                .push((name.clone(), check.regression.clone().unwrap()));
        } else if input.deleted_inputs.contains(name) {
            choice.add(check, Why::DeletedInput, true);
        } else if check.always {
            choice.add(check, Why::Always, true);
        } else if check.regression.is_some() && !known {
            choice.add(check, Why::Fixes, true);
        } else if check.edited {
            edited.push(check);
        } else if check.rule_changed {
            choice.add(check, Why::RuleChanged, true);
        } else if spill.contains(name)
            && !check.cached
            && !input
                .recent_product_catches
                .iter()
                .any(|group| group.contains(name))
        {
            choice.plan.past_budget.push(Left {
                check: name.clone(),
                cost: cost(input, check),
                score: check.share.unwrap().value,
            });
        } else if check.inputs_changed || check.digest_changed {
            own.push(check);
        } else if check.held {
            held.push(check);
        } else if input
            .recent_product_catches
            .iter()
            .any(|group| group.contains(name))
        {
            recent.push(check);
        } else {
            scored.push(check);
        }
    }
    choice.charge_retries();
    for check in edited {
        choice.add(check, Why::Edited, true);
    }
    for check in own {
        choice.add(
            check,
            if check.inputs_changed {
                Why::InputsChanged
            } else {
                Why::DigestChanged
            },
            false,
        );
    }
    let used = select_witnesses(&mut choice, &recent);
    scored.extend(recent.into_iter().filter(|c| !used.contains(&c.check)));
    choice.plan.held = left_held(input, held);
    if scored.iter().any(|c| c.share.is_some()) {
        scored.sort_by(|a, b| {
            b.share
                .map_or(0., |s| s.value)
                .total_cmp(&a.share.map_or(0., |s| s.value))
        });
        for c in scored.drain(..) {
            choice.add(c, Why::Scored, false);
        }
    }
    choice.with_nightly(scored, budget, &spill)
}

impl<'a> Choice<'a> {
    fn with_nightly(
        self,
        scored: Vec<&'a GateCheck>,
        budget: &Budget,
        spill: &BTreeSet<CheckName>,
    ) -> GatePlan {
        let mut plan = self.finish(scored, budget);
        let chosen = chosen(&plan);
        if let Some(pricing) = &mut plan.pricing {
            pricing.nightly = spill.difference(&chosen).cloned().collect();
        }
        plan
    }
}

fn select_witnesses<'a>(choice: &mut Choice<'a>, recent: &[&'a GateCheck]) -> BTreeSet<CheckName> {
    let input = &choice.input;
    let allowance = choice.allowance;
    let covered = chosen(&choice.plan);
    let mut used = BTreeSet::new();
    let mut candidates = Vec::new();
    for group in input.recent_product_catches {
        if !group.is_disjoint(&covered) || !group.is_disjoint(&used) {
            continue;
        }
        if let Some(best) = recent
            .iter()
            .copied()
            .filter(|c| group.contains(&c.check))
            .min_by(|a, b| {
                b.cached
                    .cmp(&a.cached)
                    .then_with(|| allowance.available(b).cmp(&allowance.available(a)))
                    .then_with(|| cost(input, a).total_cmp(&cost(input, b)))
                    .then(a.check.cmp(&b.check))
            })
        {
            candidates.push(best);
            used.insert(best.check.clone());
        }
    }
    candidates.sort_by(|a, b| {
        cost(input, a)
            .total_cmp(&cost(input, b))
            .then(a.check.cmp(&b.check))
    });
    for check in candidates {
        choice.add(check, Why::RecentProductCatch, false);
    }
    used
}

fn chosen(plan: &GatePlan) -> BTreeSet<CheckName> {
    plan.run
        .iter()
        .chain(&plan.cached)
        .map(|p| p.check.clone())
        .collect()
}

impl<'a> Choice<'a> {
    fn finish(mut self, scored: Vec<&'a GateCheck>, budget: &Budget) -> GatePlan {
        let input = &self.input;
        let rate = input.billions_per_cpu_second;
        let remaining = self
            .remaining
            .max(0.0)
            .min((budget.billions() - self.plan.paid_cost).max(0.0));
        let mut available = Vec::new();
        for check in scored {
            if check.cached || self.allowance.available(check) {
                available.push(check);
            } else {
                self.plan.cold.push(Left {
                    check: check.check.clone(),
                    score: unit(input, vec![check]).score(),
                    cost: cost(input, check),
                });
            }
        }
        let scored_input = GateInput {
            paid: &NO_PAYMENT,
            ..*input
        };
        let limit = Budget {
            seconds: remaining + self.plan.paid_cost,
            rate: 1.0,
            ..*budget
        };
        choose(
            &scored_input,
            &limit,
            &BTreeSet::new(),
            units(&scored_input, available),
            &mut self.started,
            &mut self.plan,
        );
        let accounted = chosen(&self.plan);
        let held: std::collections::BTreeMap<_, _> =
            input.checks.iter().map(|c| (&c.check, c.held)).collect();
        let missing: BTreeSet<_> = input
            .recent_product_catches
            .iter()
            .filter(|group| group.is_disjoint(&accounted))
            // A check whose stage keeps it out of the gate was never going to run here, so the
            // gate's budget did not displace it, and it runs after `master` moves as always.
            // Naming one made release trains 26 to 32 require a 16-minute benchmark.
            .filter_map(|group| {
                group
                    .iter()
                    .find(|check| held.get(check) == Some(&false))
                    .or_else(|| group.iter().find(|check| !held.contains_key(check)))
                    .cloned()
            })
            .collect();
        let unpaid: BTreeSet<_> = self.plan.cold.iter().map(|left| &left.check).collect();
        let deferred_products = input
            .checks
            .iter()
            .filter(|check| unpaid.contains(&check.check))
            .flat_map(|c| c.needs.iter())
            .filter(|name| !self.allowance.current.contains(*name))
            .cloned()
            .collect();
        let estimated = self.allowance.spent_cpu_s
            + (self.plan.paid_cost + self.plan.forced_cost + self.plan.scored_cost - self.exempt)
                / rate;
        self.plan.pricing = Some(Pricing {
            nightly: Vec::new(),
            limit_cpu_s: self.allowance.total_cpu_s,
            measured_cpu_s: self.allowance.spent_cpu_s,
            estimated_cpu_s: estimated,
            deferred_products,
            displaced_catches: missing.into_iter().collect(),
            overrun: estimated > self.allowance.total_cpu_s,
        });
        self.plan
    }
}
