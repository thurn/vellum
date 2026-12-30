//! From listed checks and the hub's record of them to the inputs of [`gate::plan`], and from a
//! [`GatePlan`] to the text of `ignite check --plan` (see "Where regression checks run" in
//! `docs/ignite.md`).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use ignite_core::budget::{Budget, ClassRates, billions_text};
use ignite_core::config::{Gate, Os};
use ignite_core::gate::{self, GateCheck, GateInput, GatePlan, History, Planned, Why, cost_of};
use ignite_core::ids::{CheckName, TicketId};
use ignite_core::inputs::{self, ChangedPaths, CrateGraph};
use ignite_core::manifest::{Family, Kind, Stage};
use ignite_core::protocol::hub::{CachedResult, CheckState, CheckStats, CheckStatsReply};
use ignite_core::score::{self, AreaRecord, Cost, ProductCatch};
use ignite_core::time::Timestamp;

use super::gate_history::GateHistory;
use super::sources::{TipView, tip_scoring_stats};
use super::{Checks, OpenTree, Prepared};
use crate::server::Context;
#[path = "plan_history.rs"]
mod plan_history;
pub(crate) use plan_history::edited;
use plan_history::{family_median_cost, history};
pub(super) use plan_history::{own_inputs_changed, rank};

/// How many entries `ignite check --plan` lists under `top`.
const TOP: usize = 2;

/// The cost charged to a check that has never run, in a family no check of which has a cost.
const UNKNOWN_COST: Cost = Cost::Billions(1.0);

/// The start-up of a family whose start-up the hub has not estimated.
const NO_STARTUP: Cost = Cost::Billions(0.0);

/// What starting one of the family's commands costs, as the hub estimated it: in billions of
/// instructions where the family's machines count them, otherwise in CPU seconds.
fn family_startup(reply: &CheckStatsReply) -> Cost {
    match (reply.startup_billions, reply.startup_cpu_s) {
        (Some(billions), _) => Cost::Billions(billions),
        (None, Some(seconds)) => Cost::CpuSeconds(seconds),
        (None, None) => NO_STARTUP,
    }
}

/// The areas of a change: workspace packages and second-level directories, sorted.
pub(crate) fn areas(changed: &[String], graph: &CrateGraph) -> Vec<String> {
    let areas: BTreeSet<String> = changed
        .iter()
        .map(|path| inputs::area(path, graph).to_string())
        .collect();
    areas.into_iter().collect()
}

/// Product catches for one planning pass. Read before listing so a required check's family
/// can be brought into scope and listed even if it needs a cold build.
#[derive(Clone)]
pub(super) struct GateCatches {
    pub areas: Vec<String>,
    pub records: Vec<ProductCatch>,
    /// Every check of [`GateCatches::closes`], whose families the gate lists.
    ///
    /// A check whose family runs after `master` moves is in neither: no gate runs it, so no
    /// gate's budget displaces it. Its catch used to bring the family into scope, where the gate
    /// left it unlisted and named the check as a displaced catch. Release trains 26 to 33 each
    /// ran a benchmark of 10 to 28 minutes for that name.
    pub recent: BTreeSet<CheckName>,
    /// The recent product catches in the change's areas, one set of checks per close that
    /// recorded them. The gate runs one check of each.
    pub closes: Vec<BTreeSet<CheckName>>,
    pub regressions: BTreeMap<CheckName, TicketId>,
    /// The check records this gate has read, which its planning passes share.
    pub history: Arc<GateHistory>,
}

impl GateCatches {
    pub(super) fn read(
        checks: &Checks,
        ctx: &Context,
        tree: &OpenTree,
        changed: &[String],
        ticket: Option<&TicketId>,
    ) -> Self {
        Self::read_with_history(checks, ctx, tree, changed, ticket, Arc::default())
    }

    pub(super) fn read_with_history(
        checks: &Checks,
        ctx: &Context,
        tree: &OpenTree,
        changed: &[String],
        ticket: Option<&TicketId>,
        history: Arc<GateHistory>,
    ) -> Self {
        let areas = areas(changed, &tree.graph);
        let now = ctx.clock.now();
        let records = product_catches(checks, ctx, tree, &history);
        let regressions = super::verbs::regressions_for(ctx, ticket);
        let mut by_close = BTreeMap::<(&TicketId, Timestamp), BTreeSet<CheckName>>::new();
        for catch in records
            .iter()
            .filter(|catch| catch.applies(&areas, now) && !regressions.contains_key(&catch.check))
            .filter(|catch| !checks.after_master(&catch.check))
        {
            by_close
                .entry((&catch.ticket, catch.at))
                .or_default()
                .insert(catch.check.clone());
        }
        let closes: Vec<BTreeSet<CheckName>> = by_close.into_values().collect();
        let recent = closes.iter().flatten().cloned().collect();
        Self {
            areas,
            records,
            recent,
            closes,
            regressions,
            history,
        }
    }
}

fn product_catches(
    checks: &Checks,
    ctx: &Context,
    tree: &OpenTree,
    history: &GateHistory,
) -> Vec<ProductCatch> {
    let mut catches = history
        .product_fixes(checks.history.as_ref(), ctx.clock.as_ref())
        .map_or_else(
            |error| {
                eprintln!("ignite: no product catch history from the hub: {error}");
                Vec::new()
            },
            |fixes| {
                score::product_catches(
                    fixes,
                    &ctx.config.rules,
                    &tree.graph,
                    ctx.git.as_ref(),
                    ctx.clock.now(),
                )
            },
        );
    if ctx.config.audits.enabled()
        && let Ok(reply) = ctx
            .hub
            .audit_work(&ignite_core::explore::AuditRequest::Credits)
    {
        for (check, ticket, at) in reply.credits {
            if !ctx.config.rules.fixes_catch_no_defect(check.as_str())
                && !catches
                    .iter()
                    .any(|c| c.check == check && c.ticket == ticket)
            {
                catches.push(ProductCatch {
                    check,
                    ticket,
                    at,
                    areas: vec![String::new()],
                });
            }
        }
    }
    catches
}

/// Everything the gate is chosen from, for one tree.
pub(crate) struct GateView {
    pub allowance: Option<gate::Allowance>,
    pub areas: Vec<String>,
    pub checks: Vec<GateCheck>,
    /// The hub's record of each check, where it has one.
    pub stats: BTreeMap<CheckName, CheckStats>,
    /// Checks the hub has switched off in the scored families.
    pub(super) off: BTreeSet<CheckName>,
    /// Families whose scores use the classified outcome history.
    product_scored: BTreeSet<String>,
    /// The ticket being landed, whose own regression's check must run in this gate.
    pub landing: Option<TicketId>,
    pub recent_product_catches: Vec<BTreeSet<CheckName>>,
    pub(super) deleted_inputs: BTreeSet<CheckName>,
    /// Build products the tree has never built.
    pub unbuilt: BTreeSet<String>,
    /// Billions of instructions per second of wall time that the gate's check commands
    /// achieve, which converts `[gate] seconds` to instructions.
    pub rate: f64,
    /// The checks the last gate of the same change chose by score, which count against
    /// the budget when cached (see `ignite_core::gate`).
    pub paid: BTreeSet<CheckName>,
}

/// Each class's rate for today from the hub, or the defaults when the hub cannot answer.
pub(crate) fn class_rates(ctx: &Context) -> ClassRates {
    ctx.hub.rates().unwrap_or_else(|error| {
        eprintln!("ignite: no class rates from the hub, using the defaults: {error}");
        ClassRates::default()
    })
}

/// The [`GateCheck`] of `check`, or `None` when the hub has switched it off, unless its open
/// regression ticket is `landing`: the landing that fixes a switched-off check runs it, so its
/// worker need not switch it on before landing, which made every tip round without the fix fail
/// it again.
pub(super) fn scored_record(
    check: &CheckName,
    declared: &Family,
    reply: Option<&CheckStatsReply>,
    record: Option<&CheckStats>,
    median: Cost,
    regression: Option<TicketId>,
    landing: Option<&TicketId>,
) -> Option<GateCheck> {
    let own = landing.is_some() && regression.as_ref() == landing;
    if record.is_some_and(|s| s.state == CheckState::Off) && !own {
        return None;
    }
    Some(GateCheck {
        check: check.clone(),
        always: declared.always,
        edited: false,
        inputs_changed: false,
        digest_changed: false,
        rule_changed: false,
        cached: false,
        history: record.and_then(history),
        family_rate: reply.map_or(0.0, |r| r.family_rate),
        family_median_cost: median,
        share: None,
        family_startup: reply.map_or(NO_STARTUP, family_startup),
        needs: declared.needs.clone(),
        group: None,
        // An edited package can acquire a second diagnostic while its first
        // regression is open. Only landing_view may excuse it after comparison.
        regression: regression
            .filter(|_| own || landing.is_none() || !declared.gate_edited_packages),
        held: false,
        last_result: record.and_then(|r| r.last_result),
    })
}

impl GateView {
    /// The gate checks of the regression families in `prepared`, with `hits` in the same order
    /// as their checks, for a gate landing `landing` when it is set. A check the hub has switched
    /// off is left out unless `landing` holds its open regression, and a cached result of a check
    /// that is not on is ignored. A check in `regressions` has an open regression ticket, so the
    /// planner can judge whether the change needs it to run anyway.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn new<'a>(
        prepared: &[Prepared],
        hits: &[Option<CachedResult>],
        family: impl Fn(&str) -> Option<&'a Family>,
        stats: &BTreeMap<String, Arc<CheckStatsReply>>,
        changed: &[String],
        deleted_inputs: BTreeSet<CheckName>,
        digest_changed: &BTreeSet<CheckName>,
        rules: &BTreeMap<String, String>,
        catches: GateCatches,
        landing: Option<&TicketId>,
    ) -> GateView {
        let mut view = GateView {
            allowance: None,
            areas: catches.areas,
            checks: Vec::new(),
            stats: BTreeMap::new(),
            off: BTreeSet::new(),
            product_scored: stats
                .values()
                .filter(|reply| reply.runs.is_some())
                .map(|reply| reply.family.clone())
                .collect(),
            landing: landing.cloned(),
            recent_product_catches: catches.closes,
            deleted_inputs,
            unbuilt: BTreeSet::new(),
            rate: ClassRates::default().land(),
            paid: BTreeSet::new(),
        };
        let mut hits = hits.iter();
        // Every check below is tested against the changed paths, so they are indexed once: with
        // 157,000 listed checks and a change of 3,443 files, testing each check against each path
        // took seconds.
        let index = ChangedPaths::new(changed);
        for prepared in prepared {
            let declared = family(&prepared.family).filter(|f| f.kind == Kind::Regression);
            let always = declared.is_some_and(|f| f.always_for(changed));
            let gate_inputs = declared.map(|f| f.touched_gate_inputs(changed));
            let reply = declared.and_then(|_| stats.get(&prepared.family).map(Arc::as_ref));
            // History includes checks that this change did not list. Use the whole family's
            // cost distribution, but calculate its median and index its records only once.
            let median = reply.map_or(UNKNOWN_COST, family_median_cost);
            let mut records = HashMap::new();
            if let Some(reply) = reply {
                for record in &reply.checks {
                    if record.state == CheckState::Off {
                        view.off.insert(record.check.clone());
                    }
                    records.entry(&record.check).or_insert(record);
                }
            }
            for keyed in &prepared.keyed {
                let hit = hits.next().and_then(Option::as_ref);
                let Some(declared) = declared else {
                    continue;
                };
                let check = &keyed.listed.check;
                let regression = catches.regressions.get(check).cloned();
                let record = records.get(check).copied();
                let Some(mut scored) =
                    scored_record(check, declared, reply, record, median, regression, landing)
                else {
                    continue;
                };
                let check_state = record.map_or(CheckState::On, |s| s.state);
                let named = gate_inputs
                    .iter()
                    .flatten()
                    .any(|p| check.as_str().starts_with(p));
                // A named check is reserved before ranking, which would hold it to its family's
                // share and the CPU limit. A direct test does not widen the build scope.
                scored.always = always || named;
                if named
                    && declared.gate_inputs_direct_nextest
                    && let Some(products) = &declared.list_needs
                {
                    scored.needs.clone_from(products);
                }
                scored.edited = edited(check, &index);
                scored.inputs_changed = declared.own_inputs_run_in_gate
                    && own_inputs_changed(&keyed.listed.inputs, &index);
                scored.digest_changed = digest_changed.contains(check);
                scored.rule_changed =
                    keyed.listed.rule_sample && rules.contains_key(&prepared.family);
                scored.cached = hit.is_some() && check_state == CheckState::On;
                scored.held = declared.stage != Stage::Gate;
                view.checks.push(scored);
                if let Some(record) = record {
                    view.stats.insert(check.clone(), record.clone());
                }
            }
        }
        view
    }

    /// The gate's budget: `[gate] seconds` at [`GateView::rate`].
    pub(crate) fn budget(&self, gate: &Gate) -> Budget {
        Budget {
            threshold: gate.threshold,
            seconds: gate.seconds,
            rate: self.rate,
        }
    }

    pub(crate) fn plan(&self, gate: &Gate) -> GatePlan {
        let input = GateInput {
            areas: &self.areas,
            checks: &self.checks,
            unbuilt: &self.unbuilt,
            landing: self.landing.as_ref(),
            deleted_inputs: &self.deleted_inputs,
            recent_product_catches: &self.recent_product_catches,
            paid: &self.paid,
            billions_per_cpu_second: score::BILLIONS_PER_CPU_SECOND,
        };
        match &self.allowance {
            Some(terms) => gate::priced(&input, &self.budget(gate), terms),
            None => gate::plan(&input, &self.budget(gate)),
        }
    }

    /// Why a scored check is worth its cost: its worst record over the change's areas.
    pub(super) fn reason(&self, planned: &Planned) -> String {
        match planned.why {
            Why::Always => "in the always set".to_owned(),
            Why::Edited => "edited by this change".to_owned(),
            Why::DeletedInput => "an input was deleted by this change".to_owned(),
            Why::InputsChanged => "an input of its own was changed by this change".to_owned(),
            Why::DigestChanged => "its digest changed relative to the base commit".to_owned(),
            Why::RuleChanged => "this change edits the rules it judges by".to_owned(),
            Why::Fixes => "fixes its regression".to_owned(),
            Why::RecentProductCatch => {
                "product bug in this area, fixed in the last 14 days".to_owned()
            }
            Why::Scored => {
                let Some(stats) = self.stats.get(&planned.check) else {
                    return "never run".to_owned();
                };
                let rate = self
                    .checks
                    .iter()
                    .find(|c| c.check == planned.check)
                    .map_or(0.0, |c| c.family_rate);
                let worst = stats
                    .areas
                    .iter()
                    .filter(|a| self.areas.contains(&a.area))
                    .max_by(|a, b| {
                        let p = |s: &&ignite_core::protocol::hub::AreaStats| {
                            score::probability_over_areas(
                                &[AreaRecord {
                                    runs: s.runs,
                                    failures: s.failures,
                                }],
                                rate,
                            )
                        };
                        p(a).total_cmp(&p(b))
                    });
                match worst {
                    Some(a) if self.product_scored.contains(planned.check.family()) => {
                        format!("{} product catches in {} runs", a.failures, a.runs)
                    }
                    Some(a) => format!("{} of {} runs failed", a.failures, a.runs),
                    None => format!("family rate {rate}"),
                }
            }
        }
    }
}

/// What tip verification scores a round's checks by: the areas the landings since the last
/// promoted tip touched, and the hub's record of each check.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scoring {
    pub areas: Vec<String>,
    /// One per check the hub has not switched off, with its open regression ticket.
    pub checks: Vec<GateCheck>,
}

impl super::Checks {
    /// Whether the check's family runs only in the sweep after `master` moves.
    pub(super) fn after_master(&self, check: &CheckName) -> bool {
        let families = &self.settings.manifest.families;
        families
            .get(check.family())
            .is_some_and(|declared| declared.family.after_master())
    }

    /// Checks with a recorded product-defect catch outside `[rules] budgets`, for deciding
    /// whether a non-build failure may auto-revert a landing.
    pub(crate) fn proven_checks(&self, rules: &ignite_core::config::Rules) -> BTreeSet<CheckName> {
        self.history.product_fixes().map_or_else(
            |error| {
                eprintln!("ignite: no product catch history from the hub: {error}");
                BTreeSet::new()
            },
            |fixes| score::proven_checks(&fixes, rules),
        )
    }

    /// The [`Scoring`] of `checks`, named with their families and platforms, in `tree`, for a
    /// round whose landings changed `changed`.
    pub(crate) fn scoring(
        &self,
        ctx: &Context,
        tree: &ignite_core::ids::TreeId,
        changed: &[String],
        checks: &[(CheckName, String, Option<Os>)],
    ) -> ignite_core::traits::Result<Scoring> {
        let (view, tree) = self.open(ctx, tree)?;
        let areas = areas(changed, &tree.graph);
        let families = checks.iter().map(|(_, f, _)| f.as_str());
        let catches = product_catches(self, ctx, &tree, &GateHistory::default());
        // Tip verification scores from the records as they stood at the start of the day, so
        // that the same tip gets the same selection however many rounds ran since. Each check's
        // newest result is read as it is now (see `ignite_core::tipround::STALE_S`).
        let platforms = checks.iter().map(|(_, f, os)| (f.clone(), *os)).collect();
        let now = ctx.clock.now();
        let tip = TipView {
            day: now.days(),
            now,
            clock: ctx.clock.as_ref(),
            shares: ctx.config.family_shares(),
            platforms: &platforms,
        };
        let stats = tip_scoring_stats(self, families, &areas, &catches, tip);
        let regressions = super::verbs::open_regressions(ctx);
        let medians: HashMap<_, _> = stats
            .iter()
            .map(|(name, r)| (name, family_median_cost(r)))
            .collect();
        let records: HashMap<_, _> = stats
            .values()
            .flat_map(|reply| {
                let median = medians.get(&reply.family).copied().unwrap_or(UNKNOWN_COST);
                reply
                    .checks
                    .iter()
                    .map(move |record| (&record.check, (reply, record, median)))
            })
            .collect();
        // Whether each family is in the always set, found once per family rather than once per
        // check.
        let mut always = HashMap::new();
        let mut scored: Vec<_> = checks
            .iter()
            .filter_map(|(check, family, _)| {
                let declared = &view.settings.manifest.families.get(family)?.family;
                let (reply, record, median) =
                    if let Some(&(reply, record, median)) = records.get(check) {
                        (Some(reply), Some(record), median)
                    } else if ctx.config.family_shares() {
                        let reply = stats.get(family);
                        (
                            reply,
                            None,
                            medians.get(family).copied().unwrap_or(UNKNOWN_COST),
                        )
                    } else {
                        return None;
                    };
                let mut scored = scored_record(
                    check,
                    declared,
                    reply.map(AsRef::as_ref),
                    record,
                    median,
                    regressions.get(check).cloned(),
                    None,
                )?;
                scored.always = *always
                    .entry(family)
                    .or_insert_with(|| declared.always_for(changed));
                scored.held = declared.stage == Stage::AfterMaster;
                Some(scored)
            })
            .collect();
        if ctx.config.family_shares() {
            rank(
                &mut scored,
                &view.settings.manifest,
                &catches,
                ctx.clock.now(),
            );
        }
        Ok(Scoring {
            areas,
            checks: scored,
        })
    }
}

/// The least chance of failing the gate credits a check with when ordering families, so a
/// check with no record of failing still counts for something.
const LEAST_CHANCE: f64 = 1e-4;

/// The cost of each family's checks to run in `gate_plan`, with the family's start-up, per
/// failure they are expected to find, in billions of instructions. The gate runs families in this order, smallest first, so a
/// cheap check likely to fail refuses a landing before a long family starts. A family with no
/// check to run (all from the cache) is absent and goes first.
pub(crate) fn run_order(view: &GateView, gate_plan: &GatePlan) -> BTreeMap<String, f64> {
    let mut checks = HashMap::new();
    for check in &view.checks {
        checks.entry(&check.check).or_insert(check);
    }
    let mut totals: BTreeMap<String, (f64, f64)> = BTreeMap::new();
    for planned in &gate_plan.run {
        let Some(check) = checks.get(&planned.check) else {
            continue;
        };
        let cost = check
            .history
            .as_ref()
            .map_or(check.family_median_cost, |h| h.median_cost)
            .billions(score::BILLIONS_PER_CPU_SECOND)
            .max(f64::EPSILON);
        // A score is a chance of failing per billion instructions; the always set has none.
        let chance = planned
            .score
            .map_or(check.family_rate, |score| score * cost)
            .max(LEAST_CHANCE);
        let total = totals
            .entry(planned.check.family().to_owned())
            .or_insert_with(|| {
                let startup = check
                    .family_startup
                    .billions(score::BILLIONS_PER_CPU_SECOND);
                (startup, 0.0)
            });
        total.0 += cost;
        total.1 += chance;
    }
    totals
        .into_iter()
        .map(|(family, (cost, chance))| (family, cost / chance))
        .collect()
}

/// The labelled lines of `ignite check --plan`.
pub(crate) fn plan_lines(view: &GateView, plan: &GatePlan, gate: &Gate) -> Vec<(String, String)> {
    let chosen: Vec<&Planned> = plan.run.iter().chain(&plan.cached).collect();
    let always: Vec<&Planned> = chosen
        .iter()
        .copied()
        .filter(|p| p.why == Why::Always)
        .collect();
    let gated: Vec<&Planned> = chosen
        .iter()
        .copied()
        .filter(|p| p.why != Why::Always)
        .collect();
    let cached = plan.cached.iter().filter(|p| p.why != Why::Always).count();
    let mut recent: Vec<_> = gated
        .iter()
        .filter(|p| p.why == Why::RecentProductCatch)
        .collect();
    let mut lines = Vec::new();
    if !always.is_empty() {
        let names: Vec<&str> = always.iter().map(|p| short_name(&p.check)).collect();
        lines.push((
            "always".to_owned(),
            format!("{} checks ({})", always.len(), names.join(", ")),
        ));
    }
    lines.push(budget_line(&view.budget(gate)));
    let deleted = gated.iter().filter(|p| p.why == Why::DeletedInput).count();
    let own = gated.iter().filter(|p| p.why == Why::InputsChanged).count();
    let digest = gated.iter().filter(|p| p.why == Why::DigestChanged).count();
    let rules = gated.iter().filter(|p| p.why == Why::RuleChanged).count();
    let selected = if rules == 0 && recent.is_empty() && deleted == 0 && own == 0 && digest == 0 {
        format!("above {}", gate.threshold)
    } else {
        "selected".to_owned()
    };
    lines.push((
        "gate".to_owned(),
        format!(
            "{} checks {selected}; {cached} cached, {} to run, about {} billion",
            gated.len(),
            gated.len() - cached,
            billions_text(plan.scored_cost + plan.forced_cost)
        ),
    ));
    if deleted > 0 {
        lines.push((
            "deleted".to_owned(),
            format!("{} forced by a deleted input", thousands(deleted)),
        ));
    }
    if own > 0 {
        lines.push((
            "own".to_owned(),
            format!("{} forced by a changed input of their own", thousands(own)),
        ));
    }
    if digest > 0 {
        lines.push((
            "digest".to_owned(),
            format!("{} forced by a changed digest", thousands(digest)),
        ));
    }
    if rules > 0 {
        lines.push((
            "rules".to_owned(),
            format!("{} forced by a changed rule", thousands(rules)),
        ));
    }
    lines.extend(deferred_lines(view, plan));
    if !plan.known_failing.is_empty() {
        lines.push((
            "known".to_owned(),
            format!("{} checks have open regressions", plan.known_failing.len()),
        ));
    }
    recent.sort_by_key(|p| &p.check);
    lines.extend(recent.into_iter().map(|p| {
        (
            "recent".to_owned(),
            format!("{}  {}", p.check, view.reason(p)),
        )
    }));
    let top: Vec<_> = gated
        .into_iter()
        .filter(|p| p.why != Why::RecentProductCatch)
        .collect();
    lines.extend(top_lines(view, &top));
    lines
}

/// Checks the gate left to tip verification and the reason they were deferred.
fn deferred_lines(view: &GateView, plan: &GatePlan) -> Vec<(String, String)> {
    let mut lines = Vec::new();
    if !plan.past_budget.is_empty() {
        lines.push((
            "past budget".to_owned(),
            format!(
                "{} checks above the threshold left to the tip ({} billion)",
                thousands(plan.past_budget.len()),
                billions_text(cost_of(&plan.past_budget))
            ),
        ));
    }
    if !plan.cold.is_empty() {
        lines.push((
            "cold".to_owned(),
            format!(
                "{} checks need a product this tree has never built, left to the tip ({} \
                 billion)",
                thousands(plan.cold.len()),
                billions_text(cost_of(&plan.cold))
            ),
        ));
    }
    let cached_names: BTreeSet<&CheckName> = view
        .checks
        .iter()
        .filter(|c| c.cached)
        .map(|c| &c.check)
        .collect();
    let affected = plan
        .tip
        .iter()
        .filter(|l| !cached_names.contains(&l.check))
        .count();
    lines.push((
        "tip".to_owned(),
        format!(
            "{} affected checks below the threshold",
            thousands(affected)
        ),
    ));
    lines
}

/// The `budget` line: the gate's budget in seconds, the rate it converts at, and the result.
pub(crate) fn budget_line(budget: &Budget) -> (String, String) {
    (
        "budget".to_owned(),
        format!(
            "{:.0} s of checks at {:.1} billion/s = {} billion",
            budget.seconds,
            budget.rate,
            billions_text(budget.billions())
        ),
    )
}

/// The best-scored chosen checks, a run of checks in one module with the same reason and score
/// shown as one `<module>::*` line.
fn top_lines(view: &GateView, gated: &[&Planned]) -> Vec<(String, String)> {
    let mut sorted: Vec<&Planned> = gated.to_vec();
    sorted.sort_by(|a, b| {
        b.score
            .unwrap_or(0.0)
            .total_cmp(&a.score.unwrap_or(0.0))
            .then_with(|| a.check.cmp(&b.check))
    });
    let mut entries: Vec<(String, f64, String, usize)> = Vec::new();
    for planned in sorted {
        let score = planned.score.unwrap_or(0.0);
        let reason = view.reason(planned);
        let name = planned.check.as_str();
        if let Some(last) = entries.last_mut()
            && last.2 == reason
            && format!("{:.2}", last.1) == format!("{score:.2}")
            && module(&last.0) == module(name)
        {
            last.3 += 1;
            continue;
        }
        entries.push((name.to_owned(), score, reason, 1));
    }
    let entries: Vec<(String, f64, String)> = entries
        .into_iter()
        .take(TOP)
        .map(|(name, score, reason, count)| {
            let name = if count > 1 {
                format!("{}*", module(&name))
            } else {
                name
            };
            (name, score, reason)
        })
        .collect();
    let width = entries.iter().map(|e| e.0.len()).max().unwrap_or(0) + 6;
    entries
        .into_iter()
        .enumerate()
        .map(|(index, (name, score, reason))| {
            let label = if index == 0 { "top" } else { "" };
            (
                label.to_owned(),
                format!("{name:<width$}{score:.2}  {reason}"),
            )
        })
        .collect()
}

/// A check name up to and including its last `::` or `/`.
fn module(name: &str) -> &str {
    let end = match (name.rfind("::"), name.rfind('/')) {
        (Some(colons), Some(slash)) if slash > colons => slash + 1,
        (Some(colons), _) => colons + 2,
        (None, Some(slash)) => slash + 1,
        (None, None) => name.len(),
    };
    &name[..end]
}

/// A check's name without its family, as the always line shows it.
pub(crate) fn short_name(check: &CheckName) -> &str {
    check
        .as_str()
        .split_once(':')
        .map_or(check.as_str(), |(_, name)| name)
}

/// `1204` as `1,204`.
pub(crate) fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_modules() {
        assert_eq!(thousands(1204), "1,204");
        assert_eq!(thousands(61), "61");
        assert_eq!(thousands(1_000_000), "1,000,000");
        assert_eq!(module("rust:a::tests::x"), "rust:a::tests::");
        assert_eq!(module("shots:mode/phone"), "shots:mode/");
    }

    #[test]
    fn a_check_is_edited_when_its_own_file_is() {
        let check = CheckName::new("py:tools/tests/test_a.py::one").unwrap();
        let edited = |path: &str| edited(&check, &ChangedPaths::new(&[path.to_owned()]));
        assert!(edited("tools/tests/test_a.py"));
        assert!(!edited("tools/tests/test_a"));
        assert!(!edited("tools/x.py"));
    }

    #[test]
    fn own_inputs_change_when_the_change_touches_a_path_they_name() {
        let own = [
            "engine/cards/a/set/one.rs".to_owned(),
            "data/x/**".to_owned(),
        ];
        let touched = |path: &str| own_inputs_changed(&own, &ChangedPaths::new(&[path.to_owned()]));
        assert!(touched("engine/cards/a/set/one.rs"));
        assert!(touched("data/x/y.json"));
        assert!(!touched("engine/cards/a/set/two.rs"));
    }
}
