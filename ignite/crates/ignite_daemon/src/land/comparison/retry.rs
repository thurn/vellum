//! A retry can still need to compare with the same base if the hub could not keep or
//! return the first run. Keep the check results locally and let each retry attribute
//! them against what the hub and the branch say now.

use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::path::Path;

use serde::{Deserialize, Serialize};

use ignite_core::ids::{CheckName, Commit, MachineId};
use ignite_core::protocol::hub::{ComparedCheck, ResultKey, RunStage, verdict_settings};
use ignite_core::protocol::{Class, Outcome};
use ignite_core::time::Timestamp;

use super::{CheckVerdict, Context, Question, from_shared, shared, short};
use crate::land::records::Records;
use crate::steps;

const KEEP_SECONDS: f64 = 2.0 * 3600.0;
const MOST_KEPT: usize = 4;

#[derive(PartialEq, Eq, Serialize, Deserialize)]
struct Identity {
    base: Commit,
    machine: MachineId,
    settings: String,
    verb: String,
    class: Class,
    stage: RunStage,
    /// The keys of the failures with the change, in check name order.
    inputs: Vec<ResultKey>,
}

impl Identity {
    fn new(ctx: &Context, question: &Question<'_>, checks: &[CheckName]) -> Option<Self> {
        let retry = question.retry.as_ref()?;
        if retry.options.rerun || checks.len() != question.checks.len() || steps::stop_requested() {
            return None;
        }
        let mut inputs = Vec::new();
        for check in checks {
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
            machine: ctx.machine.clone(),
            settings: verdict_settings(&ctx.config),
            verb: retry.options.verb.clone(),
            class: retry.options.class,
            stage: retry.options.manifest_stage(),
            inputs,
        })
    }
}

#[derive(Serialize, Deserialize)]
struct Saved {
    identity: Identity,
    at: Timestamp,
    verdicts: Vec<ComparedCheck>,
}

impl Saved {
    fn fresh(&self, now: Timestamp) -> bool {
        (0.0..=KEEP_SECONDS).contains(&now.seconds_since(self.at))
    }
}

/// Called only when the normal comparison would run checks. Open regressions, earlier
/// passes and shared runs keep their usual precedence. A cached result carries neither
/// a regression ticket nor the time it took to run.
pub(super) fn run<E>(
    ctx: &Context,
    records: &Records,
    question: &Question<'_>,
    checks: &[CheckName],
    run: impl FnOnce(&[CheckName]) -> Result<Vec<CheckVerdict>, E>,
) -> Result<Vec<CheckVerdict>, E> {
    let Some((ticket, identity)) = question.ticket.zip(Identity::new(ctx, question, checks)) else {
        return run(checks);
    };
    let dir = records.comparisons_dir();
    let path = dir.join(format!("{ticket}.json"));
    let mut saved = read(&path).unwrap_or_default();
    if let Some(hit) = saved
        .iter()
        .find(|entry| entry.identity == identity && entry.fresh(ctx.clock.now()))
    {
        steps::step(format!(
            "reusing the comparison for {} checks at {}",
            checks.len(),
            short(question.onto)
        ));
        return Ok(hit.verdicts.iter().cloned().map(from_shared).collect());
    }
    let verdicts = run(checks)?;
    if !steps::stop_requested()
        && let Some(complete) = complete(checks, &verdicts)
    {
        let now = ctx.clock.now();
        saved.retain(|entry| entry.fresh(now) && entry.identity != identity);
        saved.truncate(MOST_KEPT - 1);
        saved.insert(
            0,
            Saved {
                identity,
                at: now,
                verdicts: complete,
            },
        );
        if let Err(error) = write(&path, &saved) {
            eprintln!("ignite: the comparison for {ticket} was not kept: {error}");
        }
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
    Ok(verdicts)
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
