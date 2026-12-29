//! The verbs that run and explain checks: `ignite test`, `ignite check` and `ignite why`.

use ignite_core::protocol::hub::RunStage;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::sync::Arc;

use serde_json::json;

use ignite_core::ids::{CheckName, TicketId, TreeId};
use ignite_core::inputs::ChangedPaths;
use ignite_core::manifest::{Family, Kind};
use ignite_core::protocol::client::{Exit, Reply, Request};
use ignite_core::protocol::hub::CachedResult;
use ignite_core::protocol::tickets::{Status, TicketQuery};
use ignite_core::protocol::{Class, Outcome};
use ignite_git::changed::WorktreeChanges;

use super::express::{Asked, express_reply};
pub(crate) use super::gate::gate_lines;
use super::gate::notes::scope_lines;
use super::plan::{self, GateView};
use super::scope::GateChanges;
use super::time_lines::Stopwatch;
pub(crate) use super::time_lines::{built_lines, listed_line};
use super::why_record;
use super::{CheckRun, Checks, Keyed, OpenTree, Prepared, RunOptions};
use crate::land::express::ExpressLane;
use crate::server::{Context, Verb};

/// The most failures a reply lists; the rest are in its JSON.
const SHOWN_FAILURES: usize = 8;

mod test;
pub use test::TestVerb;

/// `ignite check [--plan] [--rerun]`: runs what the landing gate would run on the tree as it is,
/// or with `--plan` prints which checks it would choose and why. In a tree that changes only
/// Ignite it runs the express commands, as the landing would (see [`super::express`]).
pub struct CheckVerb {
    pub checks: Arc<Checks>,
    /// The machine's express lane, if it has one.
    pub express: Option<Arc<dyn ExpressLane>>,
}

impl Verb for CheckVerb {
    fn name(&self) -> &'static str {
        "check"
    }

    fn run(&self, ctx: &Context, req: &Request) -> Reply {
        let (_, flags) = split_args(&req.args);
        let mut current = ctx.clone();
        crate::manifests::refresh_tip_policy(&mut current);
        let ctx = &current;
        let options = options("check", req, flags.contains(&"--rerun"));
        let opening = Stopwatch::start(ctx);
        let (mut checks, mut tree) = match self.tree(ctx, req) {
            Ok(opened) => opened,
            Err(reply) => return reply,
        };
        let changed_files = || changed_paths(&checks, ctx, &tree);
        if let Some(refused) = crate::land::by_verdict::refuse_mixed(ctx, &tree.path, changed_files)
        {
            return refused;
        }
        if !flags.contains(&"--plan") {
            let format = !flags.contains(&"--no-format");
            let asked = Asked::Gate {
                format: format && !ctx.config.gate.zero_extra_builds,
            };
            let formatted = if !format
                || !ctx.config.gate.zero_extra_builds
                || ctx.config.format.rules.is_empty()
            {
                None
            } else {
                changed_files()
                    .ok()
                    .and_then(|paths| super::express::format_first(ctx, &tree, &paths))
            };
            if formatted.is_some() {
                // A workspace-wide formatter can change other files, including a manifest.
                (checks, tree) = match self.tree(ctx, req) {
                    Ok(opened) => opened,
                    Err(reply) => return reply,
                };
                if let Some(refused) =
                    crate::land::by_verdict::refuse_mixed(ctx, &tree.path, || {
                        changed_paths(&checks, ctx, &tree)
                    })
                {
                    return refused;
                }
            }
            let mut lines: Vec<_> = formatted.into_iter().collect();
            let lane = self.express.as_ref();
            if let Some(mut reply) = express_reply(lane, &checks, ctx, &tree, asked) {
                reply.text = format!("{}{}", render(&lines), reply.text);
                return reply;
            }
            let before = ctx
                .config
                .gate
                .zero_extra_builds
                .then(|| super::verdict::snapshot(ctx, &checks, &tree));
            tree.train = self.checks.begin_for_train(ctx, &tree.id, &options);
            let mut gated = checks.gate_in(
                ctx,
                &mut tree,
                &options,
                None,
                &super::Excused::new(),
                super::GatePreparation {
                    history: &std::sync::Arc::default(),
                    seed: None,
                    ends_at_fault: false,
                },
            );
            let excused = super::Excused::new();
            self.checks
                .prove_for_train(ctx, &mut tree, &options, &excused, &mut gated);
            gated.opened(ctx, opening);
            lines.extend(built_lines(&gated.run));
            lines.extend(gate_lines(&gated));
            if !gated.run.passed()
                && let Some(rerun) = rerun_command(&gated.run)
            {
                lines.push(("rerun".to_owned(), rerun));
                // Landing can compare these failures with the baseline itself. A check on a
                // dirty tree or outside a ticket cannot take that route.
                let next = if gated.confirmed_failures().is_some()
                    && crate::steps::current().is_some_and(|a| a.work().ticket.is_some())
                    && ignite_git::save::uncommitted(&tree.path).is_ok_and(|paths| paths.is_empty())
                {
                    "run `ignite land` with your landing note to compare these failures with the \
                     staging baseline. Follow its verdict to identify which failures to fix"
                } else {
                    "fix the failures and pass `ignite test` on them (plus clippy for any \
                     edited crate) before running `ignite check` again"
                };
                lines.push(("next".to_owned(), next.to_owned()));
            }
            lines.extend(super::verdict::store_lines(
                ctx, &checks, &tree, &gated, before,
            ));
            return reply(&gated.run, render(&lines));
        }
        plan_checks(ctx, &checks, &mut tree, &options)
    }
}

fn plan_checks(ctx: &Context, checks: &Checks, tree: &mut OpenTree, options: &RunOptions) -> Reply {
    let regression: Vec<(&str, &Family)> = checks
        .families()
        .filter(|(_, f)| f.kind == Kind::Regression)
        .collect();
    let mut run = CheckRun::default();
    // Without the changed paths nothing can be left out of scope.
    let read = worktree_changes(checks, ctx, tree);
    tree.gate_changes = read.as_ref().ok().cloned();
    let mut changes = read.as_deref().map_or_default(GateChanges::from);
    changes.remove_deleted_paths(tree);
    changes.rules = checks.changed_rules(ctx, tree, changes.paths, options.ticket.as_ref());
    let catches =
        plan::GateCatches::read(checks, ctx, tree, changes.paths, options.ticket.as_ref());
    let among = if read.is_ok() {
        let (mut among, left_out) =
            checks.scope_with_deletions(ctx, tree, &regression, &mut changes);
        run.out_of_scope = left_out;
        let required = super::gate::required_families(&catches, options);
        checks.select_gate_paths(ctx, tree, &mut among, &changes, &required, options);
        among
    } else {
        regression
    };
    let baselines =
        super::digest_gate::DigestBaselines::capture(checks, ctx, tree, &among, changes.paths);
    let priced =
        super::gate::pricing::Prices::new(checks, ctx, tree, &among, &changes, &catches, options);
    let ctx = priced.as_ref().map_or(ctx, |terms| &terms.ctx);
    let mut prepared = if let Some(prices) = &priced {
        checks.prepare_families(
            ctx,
            tree,
            &among,
            options,
            &mut run,
            Some(&super::prepare::Gating {
                cold: &|name, family| prices.defer_listing(name, family),
                defer: &|run| prices.defer_refused(run),
            }),
            &prices.scopes,
            None,
        )
    } else {
        checks.prepare_among(ctx, tree, &among, options, &mut run)
    };
    for family in &mut prepared {
        family.keep(|_| true, &mut run);
    }
    if read.is_ok() {
        checks.leave_unaffected(ctx, tree, &mut prepared, &changes, &mut run);
    }
    let forced = baselines.forced(checks, &prepared, options.ticket.as_ref(), changes.paths);
    changes.digest_changed_checks = forced.into_keys().collect();
    let hits = checks.lookup(&prepared, options);
    let mut view = gate_view_of(checks, ctx, tree, &prepared, &hits, &changes, catches, None);
    if let Some(prices) = &priced {
        baselines.mark_added(&mut view.checks);
        prices.filter_catches(checks, &mut view, &prepared, &run);
        prices.plan(&mut view, &prepared, &hits, &BTreeSet::new());
    }
    let mut gate_plan = view.plan(&ctx.config.gate);
    if let Some(prices) = &priced {
        prices.describe(&mut gate_plan, &run);
    }
    let mut lines = plan::plan_lines(&view, &gate_plan, &ctx.config.gate);
    lines.extend(super::gate::pricing::lines(&gate_plan));
    lines.extend(failure_lines(&run));
    lines.extend(scope_lines(&run));
    Reply {
        exit: Exit::Success,
        text: render(&lines),
        json: Some(json!({
            "run": gate_plan.run.iter().map(|p| p.check.as_str()).collect::<Vec<_>>(),
            "cached": gate_plan.cached.iter().map(|p| p.check.as_str()).collect::<Vec<_>>(),
            "past_budget": gate_plan.past_budget.len(),
            "cold": gate_plan.cold.len(),
            "displaced_catches": gate_plan.pricing.as_ref().map(|price| &price.displaced_catches),
            "deferred_products": gate_plan.pricing.as_ref().map(|price| &price.deferred_products),
            "estimated_cpu_s": gate_plan.pricing.as_ref().map(|price| price.estimated_cpu_s),
            "tip": gate_plan.tip.len(),
            "held": gate_plan.held.len(),
            "budget_billions": view.budget(&ctx.config.gate).billions(),
            "rate": view.rate,
            "scored_cost": gate_plan.scored_cost,
            "forced_cost": gate_plan.forced_cost,
            "recent_product_catches": gate_plan.run.iter().chain(&gate_plan.cached)
                .filter(|p| p.why == ignite_core::gate::Why::RecentProductCatch)
                .map(|p| p.check.as_str()).collect::<Vec<_>>(),
            "out_of_scope": run.out_of_scope,
        })),
        handle: None,
    }
}

/// `ignite why <check> [--inputs]`: prints a check's record (its cost, its failures, where it
/// runs and why), or with `--inputs` what its input hash covers.
pub struct WhyVerb {
    pub checks: Arc<Checks>,
}

impl Verb for WhyVerb {
    fn name(&self) -> &'static str {
        "why"
    }

    /// It only reads, so it may explain a check while the tree is landing.
    fn waits_for_a_held_tree(&self) -> bool {
        false
    }

    fn run(&self, ctx: &Context, req: &Request) -> Reply {
        let (words, flags) = split_args(&req.args);
        let [wanted] = words.as_slice() else {
            return Reply::text(Exit::Usage, "usage: ignite why <check> [--inputs]");
        };
        let options = options("why", req, false);
        let inputs = flags.contains(&"--inputs");
        // Outside a build tree there is nothing to list or hash, but the record can be read.
        if ctx.tree.is_none() && self.checks.trees.tree_of(&req.cwd).is_none() {
            return why_record::outside_a_tree(&self.checks, wanted, inputs);
        }
        let (checks, tree) = match self.tree(ctx, req) {
            Ok(opened) => opened,
            Err(reply) => return reply,
        };
        let families = match why_record::discover(&checks, ctx, &tree, wanted, inputs) {
            Ok(names) => names,
            Err(reply) => return reply,
        };
        let mut run = CheckRun::default();
        let prepared = checks.prepare(ctx, &tree, &families, &options, &mut run);
        let found: Vec<(&Prepared, &Keyed)> = prepared
            .iter()
            .flat_map(|p| p.keyed.iter().map(move |k| (p, k)))
            .filter(|(_, k)| matches(wanted, k.listed.check.as_str()))
            .collect();
        let exact = found
            .iter()
            .find(|(_, k)| k.listed.check.as_str() == *wanted);
        let (family, keyed) = match (exact, found.as_slice()) {
            (Some(one), _) | (None, [one]) => *one,
            (None, []) if !inputs => {
                return why_record::hub_record(&checks, wanted, &families);
            }
            (None, []) => return why_record::no_match(wanted),
            (None, many) => {
                return why_record::ambiguous(wanted, many.iter().map(|(_, k)| &k.listed.check));
            }
        };
        let hit = checks.cache().lookup(std::slice::from_ref(&keyed.key));
        let hit = hit.into_iter().next().flatten();
        let lines = if inputs {
            input_lines(&tree, keyed, hit.as_ref())
        } else {
            let single = Prepared {
                family: family.family.clone(),
                keyed: vec![keyed.clone()],
                broken: Vec::new(),
            };
            let view = gate_view(
                &checks,
                ctx,
                &tree,
                std::slice::from_ref(&single),
                std::slice::from_ref(&hit),
            );
            record_lines(ctx, &checks, &view, keyed, &family.family, hit.as_ref())
        };
        Reply::text(Exit::Success, render(&lines))
    }
}

/// What the three verbs share: finding the tree and reading the gate's inputs.
trait TreeVerb {
    fn checks(&self) -> &Checks;

    /// The tree the request came from: the one the daemon found for it, or the one that holds
    /// its working directory.
    /// The tree is opened with its own manifests, and every command on it goes through the
    /// runner returned with it (see [`Checks::open`]).
    fn tree(&self, ctx: &Context, req: &Request) -> Result<(Checks, OpenTree), Reply> {
        let checks = self.checks();
        let found = ctx.tree.clone();
        let id: TreeId = found
            .or_else(|| checks.trees.tree_of(&req.cwd))
            .ok_or_else(|| {
                Reply::text(
                    Exit::Usage,
                    format!("{} is not in a build tree", req.cwd.display()),
                )
            })?;
        checks
            .open_for(
                ctx,
                &id,
                if req.verb == "check" {
                    RunStage::Gate
                } else {
                    RunStage::Agent
                },
            )
            .map_err(|e| Reply::text(Exit::Usage, format!("cannot read tree {id}: {e}")))
    }
}

/// What the gate plan reads: the tree's changed paths and areas, and each family's record.
/// Where the changed paths cannot be read, the view has none, which suits the verbs that only
/// explain a check; the gate itself reads them first and fails when it cannot.
fn gate_view(
    checks: &Checks,
    ctx: &Context,
    tree: &OpenTree,
    prepared: &[Prepared],
    hits: &[Option<CachedResult>],
) -> GateView {
    let read = worktree_changes(checks, ctx, tree).unwrap_or_default();
    let mut changes = GateChanges::from(read.as_ref());
    let catches = plan::GateCatches::read(checks, ctx, tree, changes.paths, None);
    if !changes.deleted.is_empty() {
        let families: Vec<_> = checks
            .families()
            .filter(|(name, _)| prepared.iter().any(|p| p.family == *name))
            .collect();
        checks.scope_with_deletions(ctx, tree, &families, &mut changes);
    }
    gate_view_of(checks, ctx, tree, prepared, hits, &changes, catches, None)
}

/// The paths the tree changes since its branch left the integration branch.
pub(super) fn changed_paths(
    checks: &Checks,
    ctx: &Context,
    tree: &OpenTree,
) -> ignite_core::traits::Result<Vec<String>> {
    Ok(worktree_changes(checks, ctx, tree)?.paths.clone())
}

/// The changed paths, including which of them were deleted relative to the merge base.
pub(super) fn worktree_changes(
    checks: &Checks,
    ctx: &Context,
    tree: &OpenTree,
) -> ignite_core::traits::Result<Arc<WorktreeChanges>> {
    if let Some(changes) = &tree.gate_changes {
        return Ok(Arc::clone(changes));
    }
    worktree_changes_at(checks, ctx, &tree.path).map(Arc::new)
}

pub(super) fn worktree_changes_at(
    checks: &Checks,
    ctx: &Context,
    path: &std::path::Path,
) -> ignite_core::traits::Result<WorktreeChanges> {
    let base = ignite_core::refname::tracking_ref(
        &ctx.config.repository.remote,
        &ctx.config.repository.staging,
    );
    checks.trees.changes(path, &base)
}

/// [`gate_view`] using changed paths and deletion evidence collected by the caller, for a gate
/// landing `landing` when it is set.
#[allow(clippy::too_many_arguments)]
pub(super) fn gate_view_of(
    checks: &Checks,
    ctx: &Context,
    tree: &OpenTree,
    prepared: &[Prepared],
    hits: &[Option<CachedResult>],
    changes: &GateChanges<'_>,
    catches: plan::GateCatches,
    landing: Option<&TicketId>,
) -> GateView {
    let manifest = &checks.settings.manifest;
    let family = |name: &str| manifest.families.get(name).map(|d| &d.family);
    // Only regression families are scored in `GateView::new`; exploration families ignore stats.
    let scored = prepared.iter().filter(|p| {
        family(&p.family).is_some_and(|f| f.kind == ignite_core::manifest::Kind::Regression)
    });
    let families = scored.map(|p| (p.family.as_str(), p.keyed.len()));
    // Family-share ranking reads each check's cost and the family's totals, never per-area runs;
    // asking with one empty area omits area counts, matching `tip_stats::TipStats::read`.
    let none = [String::new()];
    let stats_areas = if ctx.config.family_shares() {
        &none[..]
    } else {
        &catches.areas[..]
    };
    let stats = catches.history.scoring_stats(
        checks.history.as_ref(),
        ctx.clock.as_ref(),
        families,
        stats_areas,
        &catches.records,
    );
    let mut deleted = changes.deleted_input_checks.clone();
    if !changes.deleted.is_empty() {
        let index = ChangedPaths::new(changes.deleted);
        for prepared in prepared {
            if let Some(family) = family(&prepared.family) {
                let listed = prepared.keyed.iter().map(|keyed| &keyed.listed);
                deleted.extend(checks.checks_with_deleted_inputs(tree, family, listed, &index));
            }
        }
    }
    let records = if ctx.config.family_shares() {
        Some(catches.records.clone())
    } else {
        None
    };
    let mut view = GateView::new(
        prepared,
        hits,
        family,
        &stats,
        changes.paths,
        deleted,
        &changes.digest_changed_checks,
        &changes.rules,
        catches,
        landing,
    );
    if let Some(records) = records {
        plan::rank(&mut view.checks, manifest, &records, ctx.clock.now());
    }
    view.unbuilt = unbuilt(ctx, tree, prepared.iter().filter_map(|p| family(&p.family)));
    // The rate of the gates of the last hour on this daemon, or the hub's for the day, and the
    // checks the change's last gate chose (see `spent`).
    let daily = plan::class_rates(ctx).land();
    let conn = checks.cache.conn();
    let memory = super::spent::GateMemory(&conn);
    view.rate = memory.rate(ctx.clock.now(), daily);
    view.paid = memory.paid(changes.paths);
    if let Some(train) = &tree.train {
        train.hold(&mut view);
    }
    view
}

/// The build products that `families` need, to be listed or to run, which `tree` has never
/// built.
pub(super) fn unbuilt<'a>(
    ctx: &Context,
    tree: &OpenTree,
    families: impl Iterator<Item = &'a Family>,
) -> BTreeSet<String> {
    let mut products = BTreeSet::new();
    for family in families {
        products.extend(family.needs.iter().cloned());
        products.extend(family.list_needs.iter().flatten().cloned());
    }
    products.retain(|product| !ctx.builds.has_built(&tree.id, product));
    products
}

/// Older hubs identify only the first check on each ticket by its title.
/// If the hub is unavailable the gate treats no check as known to fail.
pub(super) fn open_regressions(ctx: &Context) -> BTreeMap<CheckName, TicketId> {
    regressions_for(ctx, None)
}

pub(super) fn regressions_for(
    ctx: &Context,
    ticket: Option<&TicketId>,
) -> BTreeMap<CheckName, TicketId> {
    if let Ok(open) = ticket.map_or_else(
        || ctx.hub.open_regressions(),
        |id| ctx.hub.gate_regressions(id),
    ) {
        return open
            .into_iter()
            .filter(|o| !o.retiring)
            .map(|o| (o.check, o.ticket))
            .collect();
    }
    let query = TicketQuery {
        label: vec!["regression".to_owned()],
        limit: Some(1000),
        ..TicketQuery::default()
    };
    let tickets = ctx.hub.tickets(&query).unwrap_or_default();
    tickets
        .into_iter()
        .filter(|t| t.status != Status::Closed)
        .filter_map(|t| {
            let check = t.title.strip_prefix("Regression: ")?.parse().ok()?;
            Some((check, t.id))
        })
        .collect()
}

impl TreeVerb for TestVerb {
    fn checks(&self) -> &Checks {
        &self.checks
    }
}

impl TreeVerb for CheckVerb {
    fn checks(&self) -> &Checks {
        &self.checks
    }
}

impl TreeVerb for WhyVerb {
    fn checks(&self) -> &Checks {
        &self.checks
    }
}

fn options(verb: &str, req: &Request, rerun: bool) -> RunOptions {
    RunOptions {
        verb: verb.to_owned(),
        class: Class::Agent,
        stage: RunStage::Agent,
        rerun,
        ticket: None,
        session: req.session.clone(),
        reserve: None,
    }
}

/// The arguments that are not flags, and the flags.
fn split_args(args: &[String]) -> (Vec<&str>, Vec<&str>) {
    args.iter()
        .map(String::as_str)
        .partition(|a| !a.starts_with("--"))
}

/// Whether `name` is matched by `wanted`: as a pattern when it holds `*` or `?`, else as a
/// substring.
pub(crate) fn matches(wanted: &str, name: &str) -> bool {
    fn glob(pattern: &[u8], text: &[u8]) -> bool {
        match pattern.split_first() {
            None => text.is_empty(),
            Some((b'*', rest)) => (0..=text.len()).any(|i| glob(rest, &text[i..])),
            Some((b'?', rest)) => !text.is_empty() && glob(rest, &text[1..]),
            Some((c, rest)) => text.first() == Some(c) && glob(rest, &text[1..]),
        }
    }
    if !wanted.contains(['*', '?']) {
        return name.contains(wanted);
    }
    glob(wanted.as_bytes(), name.as_bytes())
}

/// Labelled lines in aligned columns.
pub(crate) fn render(lines: &[(String, String)]) -> String {
    let mut text = String::new();
    for (label, value) in lines {
        let line = format!("{label:<8} {value}");
        text.push_str(line.trim_end());
        text.push('\n');
    }
    text
}

fn reply(run: &CheckRun, text: String) -> Reply {
    let exit = if run.passed() {
        Exit::Success
    } else {
        Exit::CheckFailed
    };
    Reply {
        exit,
        text,
        json: Some(json!({
            "outcomes": run.outcomes.iter().map(|(c, o)| json!({"check": c, "outcome": o})).collect::<Vec<_>>(),
            "from_cache": run.from_cache,
            "ran": run.ran,
            "failures": run.failures.iter().map(|f| json!({
                "check": f.check, "outcome": f.outcome, "at": f.at,
                "message": f.message, "output": f.output,
            })).collect::<Vec<_>>(),
            "build_failures": run.build_failures,
            "incomplete_families": run.incomplete_families,
        })),
        handle: None,
    }
}

pub(super) fn counts(run: &CheckRun) -> String {
    let parts: Vec<String> = [
        (Outcome::Pass, "passed"),
        (Outcome::Fail, "failed"),
        (Outcome::Flaky, "flaky"),
        (Outcome::Incomplete, "incomplete"),
    ]
    .iter()
    .map(|(o, word)| (run.count(*o), word))
    .filter(|(n, _)| *n > 0)
    .map(|(n, word)| format!("{n} {word}"))
    .collect();
    if parts.is_empty() {
        "nothing ran".to_owned()
    } else {
        parts.join(", ")
    }
}

fn ran_line(run: &CheckRun) -> String {
    let verdict = if run.passed() && !run.outcomes.is_empty() {
        "all passed".to_owned()
    } else {
        counts(run)
    };
    let cache = if run.from_cache > 0 {
        format!(" ({} from cache)", run.from_cache)
    } else {
        String::new()
    };
    format!("{} checks: {verdict}{cache}", run.outcomes.len())
}

/// Shell-quote `word` with POSIX single quotes when it contains characters outside the safe
/// bare-word set.
pub(crate) fn shell_quote(word: &str) -> String {
    if !word.is_empty()
        && word.bytes().all(|b| {
            b.is_ascii_alphanumeric()
                || matches!(
                    b,
                    b'_' | b'.' | b':' | b'/' | b'@' | b'+' | b'=' | b',' | b'-'
                )
        })
    {
        word.to_owned()
    } else {
        format!("'{}'", word.replace('\'', "'\\''"))
    }
}

/// Whether `check` needs `--exact` so `ignite test` matches only that check name rather than
/// a substring, glob or parameterized sibling.
fn needs_exact(check: &str, outcomes: &[(CheckName, Outcome)]) -> bool {
    if check.bytes().any(|b| {
        (!b.is_ascii_alphanumeric() && !matches!(b, b'_' | b'.' | b':' | b'/' | b'-'))
            || b.is_ascii_digit()
    }) {
        return true;
    }
    outcomes
        .iter()
        .any(|(other, _)| other.as_str() != check && matches(check, other.as_str()))
}

/// A copy-pasteable `ignite test` command covering up to [`SHOWN_FAILURES`] distinct failed
/// checks from `run`, in failure order.
pub(crate) fn rerun_command(run: &CheckRun) -> Option<String> {
    let mut names = Vec::new();
    for failure in &run.failures {
        let check = failure.check.as_str();
        if !names.contains(&check) {
            names.push(check);
            if names.len() == SHOWN_FAILURES {
                break;
            }
        }
    }
    if names.is_empty() {
        return None;
    }
    let exact = names.iter().any(|name| needs_exact(name, &run.outcomes));
    let flag = if exact { "--exact " } else { "" };
    let args: Vec<String> = names.iter().map(|name| shell_quote(name)).collect();
    Some(format!("ignite test {flag}{}", args.join(" ")))
}

pub(super) fn failure_lines(run: &CheckRun) -> Vec<(String, String)> {
    let mut lines = Vec::new();
    for (product, output) in &run.build_failures {
        lines.push((
            "BUILD".to_owned(),
            format!("{product} failed; output in {}", output.display()),
        ));
    }
    // The build manager answers the same inputs with the same failure without building again,
    // which leaves a worker stuck when the failure was not the change's (an interrupted build).
    if !run.build_failures.is_empty() {
        lines.push((
            String::new(),
            "the same inputs get this failure again without a build; \
             `ignite check --rerun` builds again"
                .to_owned(),
        ));
    }
    for (family, output) in &run.incomplete_families {
        lines.push(if family.starts_with(super::command_room::DISK_FULL) {
            ("disk".to_owned(), family.clone())
        } else {
            let text = format!("{family}: its list failed; output in {}", output.display());
            ("INCOMPLETE".to_owned(), text)
        });
    }
    for failure in run.failures.iter().take(SHOWN_FAILURES) {
        let label = if failure.outcome == Outcome::Fail {
            "FAIL"
        } else {
            "INCOMPLETE"
        };
        lines.push((label.to_owned(), failure.check.to_string()));
        let detail: Vec<&str> = [failure.at.as_deref(), failure.message.as_deref()]
            .into_iter()
            .flatten()
            .collect();
        if !detail.is_empty() {
            lines.push((String::new(), detail.join("  ")));
        }
        // The whole output, so the agent reads it instead of running the check again with
        // `--json` or `--rerun` to see more than the summary line.
        if let Some(output) = failure.output.as_deref()
            && std::path::Path::new(output).is_file()
        {
            lines.push((String::new(), format!("output in {output}")));
        }
    }
    if run.failures.len() > SHOWN_FAILURES {
        lines.push((
            "more".to_owned(),
            format!("{} more; see --json", run.failures.len() - SHOWN_FAILURES),
        ));
    }
    lines
}

/// `2026-11-17T14:12:00.000Z` as `2026-11-17 14:12`.
fn minute(result: &CachedResult) -> String {
    result
        .at
        .to_string()
        .replace('T', " ")
        .chars()
        .take(16)
        .collect()
}

fn cache_text(hit: Option<&CachedResult>) -> String {
    match hit {
        Some(hit) => {
            let verb = if hit.outcome == Outcome::Pass {
                "passed"
            } else {
                "failed"
            };
            format!("{verb} on {} at {}", hit.machine, minute(hit))
        }
        None => "no result for these inputs".to_owned(),
    }
}

fn record_lines(
    ctx: &Context,
    checks: &Checks,
    view: &GateView,
    keyed: &Keyed,
    family_name: &str,
    hit: Option<&CachedResult>,
) -> Vec<(String, String)> {
    let check = &keyed.listed.check;
    let stats = view.stats.get(check);
    let mut lines = why_record::head_lines(checks, check.as_str(), family_name, stats);
    lines.push(("cache".to_owned(), cache_text(hit)));
    let gate_plan = view.plan(&ctx.config.gate);
    let threshold = ctx.config.gate.threshold;
    let runs = if let Some(p) = gate_plan.run.iter().chain(&gate_plan.cached).next() {
        match (p.score, &p.why) {
            (None, _) => "in every landing its inputs touch (the always set)".to_owned(),
            (Some(score), ignite_core::gate::Why::Scored) => {
                format!("in the gate: score {score:.4}, threshold {threshold}")
            }
            (Some(_), _) => format!("in the gate: {}", view.reason(p)),
        }
    } else if let Some(left) = gate_plan.past_budget.first() {
        format!("at the tip: score {:.4} is past the budget", left.score)
    } else if let Some(left) = gate_plan.cold.first() {
        format!(
            "at the tip: score {:.4}, but it needs a product this tree has never built",
            left.score
        )
    } else if let Some(left) = gate_plan.tip.first() {
        format!(
            "at the tip: score {:.4} is below the threshold {threshold}",
            left.score
        )
    } else if let Some(left) = gate_plan.held.first() {
        format!(
            "at the tip: score {:.4}, but its family's stage keeps it out of the gate",
            left.score
        )
    } else {
        "nowhere: switched off".to_owned()
    };
    lines.push(("runs".to_owned(), runs));
    lines
}

fn input_lines(
    tree: &OpenTree,
    keyed: &Keyed,
    hit: Option<&CachedResult>,
) -> Vec<(String, String)> {
    let rows: Vec<(&str, String, &str, String)> = keyed
        .inputs
        .iter()
        .map(|(path, oid)| {
            let short: String = oid.as_str().chars().take(7).collect();
            if let Some(package) = tree.graph.packages.iter().find(|p| p.dir == *path) {
                ("crate", package.name.clone(), "tree", short)
            } else if tree.tracked.contains(path) {
                ("file", path.clone(), "blob", short)
            } else {
                ("dir", path.clone(), "tree", short)
            }
        })
        .collect();
    let width = rows.iter().map(|r| r.1.len()).max().unwrap_or(0) + 2;
    let crates = rows.iter().filter(|r| r.0 == "crate").count();
    let mut lines = Vec::new();
    let mut crates_shown = 0;
    for (kind, name, object, short) in &rows {
        if *kind == "crate" {
            crates_shown += 1;
            if crates_shown > 3 {
                continue;
            }
        }
        let mut value = format!("{name:<width$}{object} {short}");
        if *kind == "crate" && crates_shown == 3 && crates > 3 {
            let _ = write!(value, "   (+{} more crates)", crates - 3);
        }
        lines.push(((*kind).to_owned(), value));
    }
    let hash = keyed.key.hash.as_str();
    lines.push((
        "hash".to_owned(),
        format!(
            "{}…{}   {}",
            &hash[..4],
            &hash[hash.len() - 4..],
            cache_text(hit)
        ),
    ));
    lines
}
