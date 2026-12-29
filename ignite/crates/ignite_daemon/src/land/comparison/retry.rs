//! Keep complete baseline comparisons locally. A retry can use them at the same base,
//! or at a descendant where the check inputs are proven unchanged. Each landing still
//! attributes the failure against current hub and branch evidence.

use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use ignite_core::ids::{CheckName, Commit, MachineId};
use ignite_core::inputs::{ChangedPaths, lock_file};
use ignite_core::protocol::hub::{
    ComparedCheck, KnownCheck, ResultKey, RunStage, verdict_settings,
};
use ignite_core::protocol::{Class, Outcome};
use ignite_core::time::Timestamp;

use super::{CheckVerdict, Context, Question, RunOutcome, from_shared, shared, short};
use crate::land::env::LandGate;
use crate::land::records::Records;
use crate::steps;

const KEEP_SECONDS: f64 = 2.0 * 3600.0;
const MOST_KEPT: usize = 4;

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Identity {
    base: Commit,
    #[serde(flatten)]
    scope: Scope,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Scope {
    machine: MachineId,
    settings: String,
    verb: String,
    class: Class,
    stage: RunStage,
    /// The keys of the failures with the change, in check name order.
    inputs: Vec<ResultKey>,
}

impl Identity {
    fn new(ctx: &Context, question: &Question<'_>) -> Option<Self> {
        let retry = question.retry.as_ref()?;
        if retry.options.rerun || steps::stop_requested() {
            return None;
        }
        let mut inputs = Vec::new();
        for check in question.checks {
            let mut keys = retry.inputs.iter().filter(|key| key.check == *check);
            let key = keys.next()?;
            if keys.next().is_some() {
                return None;
            }
            inputs.push(key.clone());
        }
        inputs.sort_unstable_by(|a, b| a.check.cmp(&b.check));
        if inputs.windows(2).any(|pair| pair[0].check == pair[1].check) {
            return None;
        }
        Some(Self {
            base: question.onto.clone(),
            scope: Scope {
                machine: ctx.machine.clone(),
                settings: verdict_settings(&ctx.config),
                verb: retry.options.verb.clone(),
                class: retry.options.class,
                stage: retry.options.manifest_stage(),
                inputs,
            },
        })
    }
}

#[derive(Serialize, Deserialize)]
struct Saved {
    identity: Identity,
    at: Timestamp,
    verdicts: Vec<ComparedCheck>,
    // Old entries can still answer at the original commit.
    #[serde(default)]
    patterns: Option<BTreeSet<String>>,
}

impl Saved {
    fn fresh(&self, now: Timestamp) -> bool {
        (0.0..=KEEP_SECONDS).contains(&now.seconds_since(self.at))
    }
}

/// A landing's cached comparison. Callers first ask the hub about current regressions and
/// verdicts, then consult this cache before waiting for a run or leasing a tree.
pub(super) struct Cache {
    path: PathBuf,
    identity: Identity,
}

impl Cache {
    pub(super) fn open(ctx: &Context, records: &Records, question: &Question<'_>) -> Option<Self> {
        let ticket = question.ticket?;
        let identity = Identity::new(ctx, question)?;
        let path = records.comparisons_dir().join(format!("{ticket}.json"));
        Some(Self { path, identity })
    }

    pub(super) fn reuse(
        &self,
        ctx: &Context,
        gate: &dyn LandGate,
        checks: &[CheckName],
        known: &[KnownCheck],
    ) -> Option<Vec<CheckVerdict>> {
        if checks.len() != self.identity.scope.inputs.len() || steps::stop_requested() {
            return None;
        }
        let saved = read(&self.path)?;
        let now = ctx.clock.now();
        let matching = || {
            saved
                .iter()
                .filter(|entry| entry.identity.scope == self.identity.scope && entry.fresh(now))
        };
        let base = &self.identity.base;
        let hit = matching()
            .find(|entry| entry.identity.base == *base)
            .or_else(|| matching().find(|entry| equivalent(ctx, gate, entry, base, known)))?;
        steps::step(format!(
            "reusing the comparison for {} checks from {} at {}",
            checks.len(),
            short(&hit.identity.base),
            short(base)
        ));
        Some(hit.verdicts.iter().cloned().map(from_shared).collect())
    }

    fn keep(&self, ctx: &Context, checks: &[CheckName], verdicts: &[CheckVerdict]) {
        if checks.len() != self.identity.scope.inputs.len() || steps::stop_requested() {
            return;
        }
        let Some(complete) = complete(checks, verdicts) else {
            return;
        };
        let patterns = verdicts
            .iter()
            .try_fold(BTreeSet::new(), |mut all, verdict| {
                if verdict.inputs.is_empty() {
                    return None;
                }
                all.extend(verdict.comparison_patterns.as_deref()?.iter().cloned());
                Some(all)
            });
        let now = ctx.clock.now();
        let mut saved = read(&self.path).unwrap_or_default();
        saved.retain(|entry| entry.fresh(now) && entry.identity != self.identity);
        saved.truncate(MOST_KEPT - 1);
        saved.insert(
            0,
            Saved {
                identity: self.identity.clone(),
                at: now,
                verdicts: complete,
                patterns,
            },
        );
        if let Err(error) = write(&self.path, &saved) {
            eprintln!(
                "ignite: the comparison in {} was not kept: {error}",
                self.path.display()
            );
        }
        let Some(dir) = self.path.parent() else {
            return;
        };
        for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|ext| ext == "json")
                && let Some(entries) = read(&path)
                && entries.iter().all(|saved| !saved.fresh(now))
            {
                let _ = fs::remove_file(path);
            }
        }
    }
}

pub(super) fn run<E>(
    cache: Option<&Cache>,
    ctx: &Context,
    checks: &[CheckName],
    run: impl FnOnce(&[CheckName]) -> Result<RunOutcome, E>,
) -> Result<RunOutcome, E> {
    let outcome = run(checks)?;
    if let (Some(cache), RunOutcome::Ran(verdicts)) = (cache, &outcome) {
        cache.keep(ctx, checks, verdicts);
    }
    Ok(outcome)
}

fn equivalent(
    ctx: &Context,
    gate: &dyn LandGate,
    saved: &Saved,
    base: &Commit,
    known: &[KnownCheck],
) -> bool {
    let old = &saved.identity.base;
    let Some(patterns) = &saved.patterns else {
        return false;
    };
    if !ctx.git.is_ancestor(old, base).unwrap_or(false) {
        return false;
    }
    // A fleet verification or landed repair may supersede what the comparison found.
    let since = |at: &Commit| {
        ctx.git.is_ancestor(old, at).unwrap_or(true)
            && ctx.git.is_ancestor(at, base).unwrap_or(true)
    };
    if known.iter().any(|row| {
        row.verified.iter().any(|run| since(&run.commit))
            || row.repairs.iter().any(|at| at != old && since(at))
            || row
                .passes
                .iter()
                .any(|pass| pass.ran_on() != old && since(pass.ran_on()))
    }) {
        return false;
    }
    let Ok(landed) = ctx.git.changed(old, base) else {
        return false;
    };
    let changed = ChangedPaths::new(&landed);
    !patterns.iter().any(|path| changed.any_matches(path))
        && saved.verdicts.iter().all(|verdict| {
            !gate.edits(&verdict.check, &changed)
                && !gate.comparison_may_rekey(ctx, &verdict.check, &landed)
                && verdict.inputs.iter().all(|input| {
                    let path = lock_file(input).unwrap_or(input);
                    !changed.holds_within(path) && !changed.holds_prefix_of(path)
                })
        })
}

fn complete(checks: &[CheckName], verdicts: &[CheckVerdict]) -> Option<Vec<ComparedCheck>> {
    if verdicts.len() != checks.len() {
        return None;
    }
    checks
        .iter()
        .map(|check| {
            let mut matching = verdicts.iter().filter(|verdict| verdict.check == *check);
            let verdict = matching.next()?;
            if matching.next().is_some() || verdict.outcome == Outcome::Flaky {
                return None;
            }
            shared(verdict)
        })
        .collect()
}

fn read(path: &Path) -> Option<Vec<Saved>> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

fn write(path: &Path, saved: &[Saved]) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let text = serde_json::to_vec(saved).map_err(io::Error::other)?;
    let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    let wrote = file.write_all(&text);
    drop(file);
    let result = wrote.and_then(|()| fs::rename(&temporary, path));
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}
