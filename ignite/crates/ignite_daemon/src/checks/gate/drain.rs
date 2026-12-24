//! Stream the first confirmed diagnostic, finish the current result batch,
//! and keep the other failures for the next gate of exactly these files.
use super::{CheckRun, Checks, Context, Item, OpenTree, Outcome, RunOptions};
use crate::checks::{Failure, Final};
use ignite_core::ids::CheckName;
use ignite_core::protocol::hub::{FlakyReport, NewResult};
use ignite_core::traits::{CommandSpec, Launcher, RunResult};
use ignite_store::local::gate_memory;
use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

/// Do not release a result from one family before all the other families
/// have drained and the whole source snapshot has been checked again.
#[derive(Default)]
pub(in crate::checks) struct Pending {
    results: Mutex<(Vec<NewResult>, Vec<FlakyReport>)>,
    moved: AtomicBool,
    pub(super) digests: Option<(Vec<String>, BTreeMap<CheckName, String>)>,
}

impl Pending {
    pub(in crate::checks) fn hold(
        &self,
        results: Vec<NewResult>,
        flaky: Vec<FlakyReport>,
        moved: bool,
    ) {
        let mut kept = self.results.lock().unwrap_or_else(PoisonError::into_inner);
        if moved {
            self.moved.store(true, Ordering::SeqCst);
        }
        kept.0.extend(results);
        kept.1.extend(flaky);
    }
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
fn snapshot(checks: &Checks, ctx: &Context, tree: &OpenTree) -> Option<String> {
    let key = crate::checks::verdict::snapshot(ctx, checks, tree).ok()?;
    serde_json::to_string(&key).ok()
}

pub(super) fn begin(checks: &Checks, ctx: &Context, tree: &mut OpenTree) -> Option<String> {
    if !ctx.config.gate.streaming() {
        return None;
    }
    tree.pending = Some(Pending::default());
    let key = snapshot(checks, ctx, tree)?;
    if let Ok(Some(text)) = gate_memory::failures(&checks.cache.conn(), &key) {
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
    before: Option<String>,
    run: &mut CheckRun,
) {
    if !ctx.config.gate.streaming() {
        return;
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
    let Some(pending) = tree.pending.take() else {
        return;
    };
    if before.is_none()
        || pending.moved.load(Ordering::SeqCst)
        || snapshot(checks, ctx, tree) != before
    {
        run.input_hashes.clear();
        run.passed_keys.clear();
        run.failed_keys.clear();
        run.incomplete_families.push((
            "the source changed during verification, run the gate again".into(),
            tree.path.clone(),
        ));
        return;
    }
    let Some(before) = before else { return };
    let (results, flaky) = pending
        .results
        .into_inner()
        .unwrap_or_else(PoisonError::into_inner);
    checks.cache.flaky(&flaky);
    checks.cache.store(&results);
    if let Some((paths, forced)) = pending.digests {
        checks.remember_digest_passes(ctx, options, &paths, &forced, run);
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

pub(in crate::checks) fn cached(ctx: &Context, stop: Option<&AtomicBool>, run: &CheckRun) {
    if let Some(failure) = run.failures.iter().find(|f| f.outcome == Outcome::Fail) {
        first(ctx, stop, failure);
    }
}

/// Claim the first failure while reading the completed batch. Its other
/// results still reach the cache even after peers are stopped.
pub(in crate::checks) fn first(ctx: &Context, stop: Option<&AtomicBool>, failure: &Failure) {
    if ctx.config.gate.streaming()
        && let Some(stop) = stop
        && !stop.swap(true, Ordering::SeqCst)
    {
        crate::steps::note_failed(failure.check.as_str());
        let mut notice = format!("First confirmed failure · {}", diagnostic(failure));
        if let Some(text) = failure.output.as_deref().and_then(excerpt) {
            notice.push('\n');
            notice.push_str(&text);
        }
        emit(&notice);
    }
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

pub(in crate::checks) fn complete(ctx: &Context, stop: Option<&AtomicBool>, finals: &[Final]) {
    for (keyed, outcome, failure, ..) in finals {
        if *outcome == Outcome::Fail {
            if ctx.config.gate.streaming() && stop.is_some() {
                if let Some(failure) = failure {
                    first(ctx, stop, failure);
                }
            } else {
                crate::steps::note_failed(keyed.listed.check.as_str());
                if let Some(stop) = stop {
                    stop.store(true, Ordering::SeqCst);
                }
            }
        }
    }
}

struct PeerCommands {
    launcher: Arc<dyn Launcher>,
    stop: Arc<AtomicBool>,
}
impl Launcher for PeerCommands {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        self.launcher
            .run_until(spec, &|| self.stop.load(Ordering::SeqCst))
    }
    fn run_until(&self, spec: &CommandSpec, cancelled: &(dyn Fn() -> bool + Sync)) -> RunResult {
        self.launcher
            .run_until(spec, &|| cancelled() || self.stop.load(Ordering::SeqCst))
    }
}

/// `ctx` with a launcher that ends each command once `stop` is raised.
pub(super) fn ending(ctx: &Context, stop: &Arc<AtomicBool>) -> Context {
    let mut ctx = ctx.clone();
    ctx.launcher = Arc::new(PeerCommands {
        launcher: ctx.launcher.clone(),
        stop: stop.clone(),
    });
    ctx
}

/// Hold heavy products in this queue until runnable checks pass. A product
/// not yet admitted cannot be stranded in the daemon's build queue after a
/// failure. Checks with no build run concurrently. A release train waits for its repair, so the
/// gate of a repair starts all its builds at once too.
pub(super) fn queue(
    checks: &Checks,
    ctx: &Context,
    tree: &OpenTree,
    families: Vec<(String, Vec<Item>)>,
    options: &RunOptions,
    run: &mut CheckRun,
) {
    let stop = Arc::new(AtomicBool::new(false));
    let ctx = ending(ctx, &stop);
    let (ready, waiting): (Vec<_>, Vec<_>) = families.into_iter().partition(|(name, items)| {
        let family = &checks.settings.manifest.families[name].family;
        items.iter().all(|(_, hit)| {
            hit.as_ref()
                .is_some_and(|r| r.outcome == Outcome::Pass || r.machine == ctx.machine)
        }) || !family.builds && family.needs.is_empty()
    });
    let at_once = |families: Vec<(String, Vec<Item>)>, run: &mut CheckRun| {
        let ran = crate::checks::prepare::on_threads(families, |(family, items), own| {
            checks.execute(
                &ctx,
                tree,
                &family,
                items,
                options,
                own,
                Some(crate::checks::execute::Stop::fail_fast(&stop)),
            );
        });
        for ((), own) in ran {
            run.absorb(own);
        }
    };
    at_once(ready, run);
    // Only share builds within this admitted group, after the runnable checks pass.
    let _pending = (run.passed() && !stop.load(Ordering::SeqCst))
        .then(|| checks.stage_execution_builds(&ctx, tree, &waiting, options));
    if tree.train.is_some() && run.passed() && !stop.load(Ordering::SeqCst) {
        return at_once(waiting, run);
    }
    for (family, items) in waiting {
        if !run.passed() || stop.load(Ordering::SeqCst) {
            run.skipped = run
                .skipped
                .saturating_add(u32::try_from(items.len()).unwrap_or(u32::MAX));
            continue;
        }
        let mut own = CheckRun::default();
        checks.execute(
            &ctx,
            tree,
            &family,
            items,
            options,
            &mut own,
            Some(crate::checks::execute::Stop::fail_fast(&stop)),
        );
        run.absorb(own);
    }
}
