//! Stream the first confirmed diagnostic, look for more failures for a while (`grace.rs`), and
//! keep the other failures for the next gate of exactly these files.
use super::grace::Grace;
use super::{CheckRun, Checks, Context, Excused, Item, OpenTree, Outcome, RunOptions};
use crate::checks::execute::Stop;
use crate::checks::rule_sample::Forced;
use crate::checks::{Failure, Final};
use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::hub::{FlakyReport, NewResult, VerdictKey};
use ignite_core::traits::{CommandSpec, Launcher, RunResult, Yields};
use ignite_store::local::gate_memory;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, PoisonError};

/// Do not release a result from one family before all the other families
/// have drained and the whole source snapshot has been checked again.
pub(in crate::checks) struct Pending {
    pub(super) forced: Option<Forced>,
    shared: Arc<Shared>,
}

/// The gate and the checks listed at the train stage judge the same files.
/// Both wait for one final snapshot before publishing their results.
#[derive(Default)]
struct Shared {
    train: Option<Arc<Grace>>,
    results: Mutex<(Vec<NewResult>, Vec<FlakyReport>)>,
    /// The checks whose inputs changed while they ran, each with those inputs.
    moved: Mutex<BTreeMap<CheckName, Vec<String>>>,
    /// The checks the landing left to its replay or knows to fail (see `super::Excused`).
    excused: BTreeSet<CheckName>,
}

impl OpenTree {
    /// Both parts of a streaming train gate share one deadline for diagnostics.
    pub(in crate::checks) fn train_grace(&self) -> Option<&Arc<Grace>> {
        self.pending.as_ref()?.shared.train.as_ref()
    }

    pub(in crate::checks) fn train_refused(&self) -> bool {
        self.train_grace().is_some_and(|g| g.began())
    }

    /// No more listing is needed once the gate will refuse the landing.
    /// Optional train discovery also has its own deadline.
    pub(in crate::checks) fn listing_expired(&self, ctx: &Context) -> bool {
        self.train_refused()
            || self
                .list_until
                .is_some_and(|until| ctx.clock.now() >= until)
    }
}

impl Grace {
    pub(super) fn for_gate(ctx: &Context, tree: &OpenTree) -> Arc<Self> {
        tree.train_grace()
            .cloned()
            .unwrap_or_else(|| Arc::new(Self::new(ctx)))
    }
}

impl Pending {
    pub(super) fn beside(&self) -> Self {
        Self {
            forced: None,
            shared: self.shared.clone(),
        }
    }

    pub(in crate::checks) fn hold(&self, results: Vec<NewResult>, flaky: Vec<FlakyReport>) {
        let mut kept = self
            .shared
            .results
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        kept.0.extend(results);
        kept.1.extend(flaky);
    }

    /// Drops from `broken`, listed checks that cannot be keyed, those this gate leaves out
    /// anyway: a check whose manifest entry is invalid on an old base is run on the replay.
    pub(in crate::checks) fn drop_excused(&self, broken: &mut Vec<Failure>) {
        broken.retain(|failure| !self.shared.excused.contains(&failure.check));
    }

    /// Notes each check of `finals` that has an input in `moved`, the paths that changed while
    /// the checks ran.
    pub(in crate::checks) fn note_moved(&self, finals: &[Final], moved: &BTreeSet<String>) {
        if moved.is_empty() {
            return;
        }
        let mut noted = self
            .shared
            .moved
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        for (keyed, ..) in finals {
            let inputs = keyed.inputs.iter().map(|(path, _)| path);
            let paths: Vec<String> = inputs.filter(|p| moved.contains(*p)).cloned().collect();
            if !paths.is_empty() {
                noted.insert(keyed.listed.check.clone(), paths);
            }
        }
    }
}

/// Up to three of `paths`, and how many more there are.
fn some_of(paths: &[String]) -> String {
    let shown = paths.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
    match paths.len().saturating_sub(3) {
        0 => shown,
        more => format!("{shown} and {more} more"),
    }
}

/// Makes each check of `moved` incomplete in `run`, whatever it answered: its inputs changed
/// while it ran, so its answer may be about other files than the gate judges.
///
/// Until 2026-12-24 one such check made the gate distrust every check, also when the files were
/// back as they were at the gate's end. A check that wrote drafts over card files and restored
/// them did that to landings all morning, after every check of theirs had passed.
fn distrust(run: &mut CheckRun, moved: &BTreeMap<CheckName, Vec<String>>) {
    for (check, paths) in moved {
        let Some((_, outcome)) = run.outcomes.iter_mut().find(|(c, _)| c == check) else {
            continue;
        };
        *outcome = Outcome::Incomplete;
        let said = run.failures.iter().find(|f| f.check == *check);
        let output = said.and_then(|f| f.output.clone());
        run.failures.retain(|f| f.check != *check);
        run.failures.push(Failure {
            check: check.clone(),
            outcome: Outcome::Incomplete,
            at: None,
            message: Some(format!(
                "inputs changed during the run ({}); run the check again",
                some_of(paths)
            )),
            output,
            reason: None,
        });
        run.input_hashes.remove(check);
        run.passed_keys.retain(|key| key.check != *check);
        run.verified_inputs.remove(check);
        run.failed_keys.retain(|key| key.check != *check);
    }
}

/// Why a gate that began at `before` and ended at `after` cannot vouch for the files it judged,
/// naming the files that differ.
fn changed_source(
    ctx: &Context,
    before: Option<&VerdictKey>,
    after: Option<&VerdictKey>,
) -> String {
    let (Some(before), Some(after)) = (before, after) else {
        return "the files of the tree could not be read to compare them, run the gate again"
            .into();
    };
    let trees = Commit::new(before.tree.clone())
        .ok()
        .zip(Commit::new(after.tree.clone()).ok());
    // Git compares two trees as it compares two commits.
    let paths = trees
        .and_then(|(from, to)| ctx.git.changed(&from, &to).ok())
        .unwrap_or_default();
    if paths.is_empty() {
        return "the source changed during verification, run the gate again".into();
    }
    format!(
        "the source changed during verification ({}), run the gate again",
        some_of(&paths)
    )
}

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

fn emit(text: &str) {
    if let Some(activity) = crate::steps::current() {
        activity.gate_notice(text);
    }
}

/// Only the live command is entitled to a new failure line. The previous
/// run's summary must never enter the activity's list of current failures.
fn snapshot(checks: &Checks, ctx: &Context, tree: &OpenTree) -> Option<VerdictKey> {
    crate::checks::verdict::snapshot(ctx, checks, tree)
        .inspect_err(|error| eprintln!("ignite: the gate could not read its tree: {error}"))
        .ok()
}

/// The name under which the failures of a gate on the files of `key` are remembered.
fn memory_key(key: &VerdictKey) -> Option<String> {
    serde_json::to_string(key).ok()
}

pub(super) fn begin(
    checks: &Checks,
    ctx: &Context,
    tree: &mut OpenTree,
    excused: &Excused,
) -> Option<VerdictKey> {
    if !ctx.config.gate.streaming() {
        return None;
    }
    tree.pending = Some(Pending {
        forced: None,
        shared: Arc::new(Shared {
            train: tree.train.as_ref().map(|_| Arc::new(Grace::new(ctx))),
            excused: excused.keys().cloned().collect(),
            ..Shared::default()
        }),
    });
    let key = snapshot(checks, ctx, tree)?;
    if let Ok(Some(text)) = gate_memory::failures(&checks.cache.conn(), &memory_key(&key)?) {
        emit(&format!("Previous gate on these files · {text}"));
    }
    Some(key)
}

fn diagnostic(failure: &Failure) -> String {
    let mut fields = vec![failure.check.to_string()];
    for text in [&failure.at, &failure.message, &failure.output]
        .into_iter()
        .flatten()
    {
        let clean: String = text
            .chars()
            .filter(|c| !c.is_control() || *c == '\n')
            .take(1024)
            .collect();
        fields.push(clean);
    }
    fields.join(" · ")
}

pub(super) fn finish(
    checks: &Checks,
    ctx: &Context,
    tree: &mut OpenTree,
    options: &RunOptions,
    before: Option<&VerdictKey>,
    run: &mut CheckRun,
) {
    if !ctx.config.gate.streaming() {
        return;
    }
    let pending = tree.pending.take();
    let after = snapshot(checks, ctx, tree);
    let unchanged = before.is_some() && after.as_ref() == before;
    if let Some(pending) = pending.as_ref().filter(|_| unchanged) {
        let moved = pending
            .shared
            .moved
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        distrust(run, &moved);
    }
    let mut groups = BTreeMap::new();
    for failure in run.failures.iter().filter(|f| f.outcome == Outcome::Fail) {
        groups
            .entry(failure.check.family())
            .or_insert_with(Vec::new)
            .push(failure);
    }
    let mut lines = Vec::new();
    for (family, failures) in groups {
        let details = failures
            .iter()
            .take(20)
            .map(|f| diagnostic(f))
            .collect::<Vec<_>>()
            .join("\n");
        lines.push(format!("{family} · {} failed\n{details}", failures.len()));
    }
    let summary =
        (!lines.is_empty()).then(|| lines.join("\n").chars().take(4096).collect::<String>());
    if let Some(text) = &summary {
        emit(&format!("Gate summary · {text}"));
    }
    let Some(pending) = pending else {
        return;
    };
    if !unchanged {
        run.input_hashes.clear();
        run.passed_keys.clear();
        run.verified_inputs.clear();
        run.failed_keys.clear();
        run.incomplete_families.push((
            changed_source(ctx, before, after.as_ref()),
            tree.path.clone(),
        ));
        return;
    }
    checks.remember_candidate_scope(tree, options, before);
    let Some(before) = before.and_then(memory_key) else {
        return;
    };
    let (results, flaky) = Arc::into_inner(pending.shared)
        .expect("all gate threads have joined")
        .results
        .into_inner()
        .unwrap_or_else(PoisonError::into_inner);
    checks.cache.flaky(&flaky);
    checks.store_results(ctx, tree, &results);
    if let Some(forced) = pending.forced {
        checks.remember_forced(ctx, options, &forced, run);
    }
    if let Err(error) = gate_memory::remember_failures(
        &checks.cache.conn(),
        &before,
        summary.as_deref(),
        ctx.clock.now().millis(),
    ) {
        eprintln!("ignite: could not remember the gate failures: {error}");
    }
}

pub(in crate::checks) fn cached(ctx: &Context, stop: Option<Stop<'_>>, run: &CheckRun) {
    if let Some(failure) = run.failures.iter().find(|f| f.outcome == Outcome::Fail) {
        first(ctx, stop, failure);
    }
}

/// Claim the first failure while reading the completed batch. Its other
/// results still reach the cache even after peers are stopped.
pub(in crate::checks) fn first(ctx: &Context, stop: Option<Stop<'_>>, failure: &Failure) {
    if ctx.config.gate.streaming()
        && let Some(stop) = stop
        && stop.raise()
    {
        announce(
            failure.check.as_str(),
            &diagnostic(failure),
            failure.output.as_deref(),
        );
    }
}

/// Only the final listing error refuses the gate. A failed attempt can still
/// recover on retry. No individual test has a verdict when its listing fails.
pub(in crate::checks) fn listing_failed(tree: &OpenTree, family: &str, output: &std::path::Path) {
    if let Some(grace) = tree.train_grace()
        && !crate::steps::leave::left()
        && !crate::steps::stop_requested()
        && grace.begin()
    {
        let check = format!("{family}:*");
        let detail = format!("{check} · listing failed · {}", output.display());
        announce(&check, &detail, output.to_str());
    }
}

fn announce(check: &str, detail: &str, output: Option<&str>) {
    crate::steps::note_failed(check);
    let mut notice = format!("First confirmed failure · {detail}");
    if let Some(text) = output.and_then(excerpt) {
        notice.push('\n');
        notice.push_str(&text);
    }
    emit(&notice);
}

/// Read only a bounded tail. The full log stays available at its path.
fn excerpt(path: &str) -> Option<String> {
    use std::io::{Read, Seek, SeekFrom};
    let mut file = std::fs::File::open(path).ok()?;
    let info = file.metadata().ok()?;
    if !info.is_file() || info.len() == 0 {
        return None;
    }
    file.seek(SeekFrom::Start(info.len().saturating_sub(2048)))
        .ok()?;
    let mut bytes = Vec::new();
    file.take(2048).read_to_end(&mut bytes).ok()?;
    Some(
        String::from_utf8_lossy(&bytes)
            .chars()
            .filter(|c| !c.is_control() || *c == '\n')
            .collect(),
    )
}

pub(in crate::checks) fn complete(ctx: &Context, stop: Option<Stop<'_>>, finals: &[Final]) {
    for (keyed, outcome, failure, ..) in finals {
        if *outcome == Outcome::Fail {
            if ctx.config.gate.streaming() && stop.is_some() {
                if let Some(failure) = failure {
                    first(ctx, stop, failure);
                }
            } else {
                crate::steps::note_failed(keyed.listed.check.as_str());
                if let Some(stop) = stop {
                    stop.raise();
                }
            }
        }
    }
}

struct PeerCommands {
    launcher: Arc<dyn Launcher>,
    ended: Arc<dyn Fn() -> bool + Send + Sync>,
}
impl Launcher for PeerCommands {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        self.launcher.run_until(spec, &|| (self.ended)())
    }
    fn run_until(&self, spec: &CommandSpec, cancelled: &(dyn Fn() -> bool + Sync)) -> RunResult {
        self.launcher
            .run_until(spec, &|| cancelled() || (self.ended)())
    }
    fn run_until_yielding(
        &self,
        spec: &CommandSpec,
        held: &dyn Yields,
        cancelled: &(dyn Fn() -> bool + Sync),
    ) -> RunResult {
        self.launcher
            .run_until_yielding(spec, held, &|| cancelled() || (self.ended)())
    }
    fn cores_wanted(&self) -> bool {
        self.launcher.cores_wanted()
    }
}

/// `ctx` with a launcher that ends each command once `stop` is raised.
pub(in crate::checks) fn ending(ctx: &Context, stop: &Arc<AtomicBool>) -> Context {
    let stop = stop.clone();
    ending_when(ctx, Arc::new(move || stop.load(Ordering::SeqCst)))
}

/// `ctx` with a launcher that ends each command once `ended` returns true.
pub(super) fn ending_when(ctx: &Context, ended: Arc<dyn Fn() -> bool + Send + Sync>) -> Context {
    let mut ctx = ctx.clone();
    ctx.launcher = Arc::new(PeerCommands {
        launcher: ctx.launcher.clone(),
        ended,
    });
    ctx
}

/// Takes from `run`, a family that started after the gate's first failure, the checks it could
/// not judge, and counts them as not run. The landing is refused for its failures alone: with an
/// incomplete check among them, it would not compare them with `staging`.
fn verdicts_only(run: &mut CheckRun) {
    unjudged(run);
    run.build_failures.clear();
    run.incomplete_families.clear();
}

/// Takes from `run` the checks that were ended before they had a verdict, and counts them as
/// not run.
pub(super) fn unjudged(run: &mut CheckRun) {
    let judged = |outcome: Outcome| outcome != Outcome::Incomplete;
    let before = run.outcomes.len();
    run.outcomes.retain(|(_, outcome)| judged(*outcome));
    run.failures.retain(|failure| judged(failure.outcome));
    let unjudged = u32::try_from(before - run.outcomes.len()).unwrap_or(u32::MAX);
    run.ran = run.ran.saturating_sub(unjudged);
    run.skipped = run.skipped.saturating_add(unjudged);
}

/// Hold heavy products in this queue until runnable checks pass. A product
/// not yet admitted cannot be stranded in the daemon's build queue after a
/// failure. Checks with no build run concurrently. A release train waits for its repair, so the
/// gate of a repair starts all its builds at once too. After the first confirmed failure, the
/// families whose products are already built run for as long as `grace` allows.
fn queue(
    checks: &Checks,
    ctx: &Context,
    tree: &OpenTree,
    families: Vec<(String, Vec<Item>)>,
    options: &RunOptions,
    run: &mut CheckRun,
    grace: &Arc<Grace>,
) {
    let ended = grace.clone();
    let ctx = ending_when(ctx, Arc::new(move || ended.over()));
    let (ready, waiting): (Vec<_>, Vec<_>) = families.into_iter().partition(|(name, items)| {
        let family = &checks.settings.manifest.families[name].family;
        items.iter().all(|(_, hit)| {
            hit.as_ref()
                .is_some_and(|r| r.outcome == Outcome::Pass || r.machine == ctx.machine)
        }) || !family.builds && family.needs.is_empty()
    });
    let at_once = |families: Vec<(String, Vec<Item>)>, run: &mut CheckRun| {
        let after_failure = grace.began();
        let ran = crate::checks::prepare::on_threads(families, |(family, items), own| {
            let stop = Some(Stop::after(grace));
            checks.execute(&ctx, tree, &family, items, options, own, stop);
        });
        for ((), mut own) in ran {
            if after_failure {
                verdicts_only(&mut own);
            }
            run.absorb(own);
        }
    };
    // `execute` leaves out a family that needs a build, and every family once the time is over.
    let after_failure = |families: Vec<(String, Vec<Item>)>, run: &mut CheckRun| {
        if grace.side_by_side() {
            return at_once(families, run);
        }
        for family in families {
            at_once(vec![family], run);
        }
    };
    if grace.began() {
        after_failure(ready, run);
        return after_failure(waiting, run);
    }
    at_once(ready, run);
    // Only share builds within this admitted group, after the runnable checks pass.
    let pending = (run.passed() && !grace.began())
        .then(|| checks.stage_execution_builds(&ctx, tree, &waiting, options));
    if tree.train.is_some() && run.passed() && !grace.began() {
        return at_once(waiting, run);
    }
    let mut waiting = waiting.into_iter();
    while run.passed()
        && !grace.began()
        && let Some(family) = waiting.next()
    {
        at_once(vec![family], run);
    }
    drop(pending);
    if grace.began() {
        return after_failure(waiting.collect(), run);
    }
    for (_, items) in waiting {
        run.skipped = run
            .skipped
            .saturating_add(u32::try_from(items.len()).unwrap_or(u32::MAX));
    }
}

impl Checks {
    /// Run the selected families in priority order. A streaming gate gives
    /// checks that need no build a short time to report additional failures.
    pub(in crate::checks) fn run_families(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        families: Vec<(String, Vec<Item>)>,
        options: &RunOptions,
        run: &mut CheckRun,
    ) {
        let grace = Grace::for_gate(ctx, tree);
        self.run_families_within(ctx, tree, families, options, run, &grace);
    }

    /// [`Checks::run_families`], as one of several calls that share `grace`: the time the gate
    /// goes on for after its first confirmed failure.
    pub(super) fn run_families_within(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        families: Vec<(String, Vec<Item>)>,
        options: &RunOptions,
        run: &mut CheckRun,
        grace: &Arc<Grace>,
    ) {
        if ctx.config.gate.streaming() {
            return queue(self, ctx, tree, families, options, run, grace);
        }
        let _pending = self.stage_execution_builds(ctx, tree, &families, options);
        let stop = AtomicBool::new(false);
        let stop = (options.verb != "check").then(|| Stop::fail_fast(&stop));
        let ran = crate::checks::prepare::on_threads(families, |(family, items), own| {
            self.execute(ctx, tree, &family, items, options, own, stop);
        });
        for ((), own) in ran {
            run.absorb(own);
        }
    }
}
