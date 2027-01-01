//! Plays one batch of an exploration family: how many checks it takes, how many commands run
//! them at once, and which checks a free worker takes next.
//!
//! On the night of 2026-12-22 the `fuzz` and `oracle-generated` audits kept about 1.3 of their
//! containers' 4 cores busy. An `oracle-generated` batch was about 110 checks, whose 40 CPU
//! seconds went mostly to starting the two oracles. A `fuzz` batch ended with cores idle while
//! its last checks ran, and both compiled and replayed failures on one core. So a family that
//! runs one command at a time gets a batch sized by what its checks cost ([`Costs`]), and the
//! workers of the others go on with the family's next checks until the allowance is used.

use std::collections::{HashSet, VecDeque};
use std::fs;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use ignite_core::explore::{Assignment, Completion};
use ignite_core::ids::{CheckName, TreeId};
use ignite_core::manifest::Family;
use ignite_core::protocol::hub::ExplorationFind;
use ignite_core::protocol::{Outcome, Usage};
use ignite_core::traits::{Result, RunResult};

use super::costs::Costs;
use super::meter::{ALLOWANCE_SPENT, Meter};
use crate::checks::adapters;
use crate::idle::Idle;
use crate::idle::state::NewCheck;
use crate::server::Context;

/// The part of the batch's allowance a batch sized by cost is meant to use. A command may run
/// for the allowance divided by its cores, so one that keeps fewer cores busy than it holds
/// needs the rest to finish in time.
const BATCH_SHARE: f64 = 0.7;

/// The most checks one command is given, whose names are its arguments.
const MAX_CHECKS: usize = 8192;

/// How often a batch asks a family's `next` command for more checks to reach its size.
const MAX_ASKS: usize = 8;

/// How much longer than measured a check may take and still end before the batch's deadline.
const SLACK: f64 = 1.15;

pub(super) type SliceResult = std::result::Result<(Vec<NewCheck>, Vec<ExplorationFind>), String>;

/// How a batch's checks are divided among commands.
pub(super) struct Shape {
    /// Commands that run at once.
    pub workers: usize,
    /// Cores each command asks for.
    pub cores: u32,
    /// Checks per command, when it is fixed.
    pub slice: Option<usize>,
}

/// Whether the family's commands take turns, so that one command plays the whole batch.
fn one_command(family: &Family) -> bool {
    !family.grows && !family.resources.is_empty()
}

impl Idle {
    // At the highest possible four-family share (55%), the busiest worker
    // can spend up to 33 CPU hours between 9 PM and 6 AM on four cores.
    // Use the machine's shared schedulable cores (`Limits::cores`), not
    // `max_per_command()` (which is 2 on a 4-core cloud container).
    pub(super) fn parallel(&self, job: &Assignment) -> u32 {
        if job.ticket.is_some() && job.matrix.is_none() {
            self.settings.shared_cores.clamp(1, 4)
        } else {
            1
        }
    }

    /// Growing families run as few commands as `Limits::max_per_command` allows to reach
    /// `parallel` cores. Families holding a shared resource run one command at a time, so one
    /// worker gets `family.cores` instead of queuing extra threads behind the resource lock.
    /// Also sizes the meter's per-command time limit to the cores the batch can use.
    pub(super) fn batch_shape(
        &self,
        family: &Family,
        parallel: usize,
        count: usize,
        meter: &Meter,
    ) -> Shape {
        let per_cmd = self.settings.cores.max(1) as usize;
        let shape = if family.grows {
            let workers = parallel.div_ceil(per_cmd).min(count).max(1);
            Shape {
                workers,
                cores: parallel.div_ceil(workers).min(per_cmd).min(count).max(1) as u32,
                slice: Some(count.div_ceil(workers)),
            }
        } else if one_command(family) {
            // A cloud container runs nothing else, so there one command may hold every core.
            let most = if meter.whole { parallel } else { per_cmd };
            let wanted = family.cores.map_or(1, |c| c.max(1) as usize);
            Shape {
                workers: 1,
                cores: wanted.min(parallel).min(most).min(count).max(1) as u32,
                slice: None,
            }
        } else {
            Shape {
                workers: parallel.min(count).max(1),
                cores: 1,
                slice: None,
            }
        };
        // Size the per-command wall-clock cap to the total cores this batch can use, so a
        // leftover single check gets the full batch allowance instead of a quarter of it.
        meter.set_parallel(
            (shape.workers as u32)
                .saturating_mul(shape.cores)
                .min(count as u32)
                .max(1),
        );
        shape
    }

    /// Plays the next batch, returning any reason it has no outcome and whether it used saved
    /// checks. A command stopped at its time limit keeps the results of the checks it
    /// finished, and the checks it did not reach stay first in the saved batch. On 2026-12-13
    /// the nightly `exhaust` and `fuzz` batches built their products out of the same
    /// allowance, so each command's share of what was left ran out mid-batch. Every finished
    /// check was then thrown away, and 3878 CPU seconds produced no result.
    pub(super) fn play_batch(
        &self,
        ctx: &Context,
        job: &Assignment,
        tree: &TreeId,
        path: &Path,
        meter: &Meter,
        result: &mut Completion,
    ) -> Result<(Option<String>, bool)> {
        let name = &job.family;
        let family = &self.audit_family(ctx, path, name)?;
        self.rerun.prepare_audit(ctx, tree, name, &family.needs)?;
        if let Some(why) = self.freshen(ctx, family, tree, path, meter)? {
            return Ok((Some(why), false));
        }
        let key = format!("audit:{}:{name}", job.commit);
        self.drop_earlier_batches(&key, name)?;
        let costs = self.state().costs.get(name).cloned().unwrap_or_default();
        let parallel = self.parallel(job) as usize;
        let nightly = job.ticket.is_some();
        let sized = (nightly && one_command(family))
            .then(|| costs.checks_for(meter.left() * BATCH_SHARE))
            .flatten()
            .map(|checks| checks.min(MAX_CHECKS));
        let mut batch = self.state().batches.get(&key).cloned().unwrap_or_default();
        let used_saved_checks = !batch.is_empty();
        if batch.is_empty() && meter.expired() {
            return Ok((Some("the nightly allocation expired".into()), false));
        }
        let cores = family.cores.unwrap_or(1).min(parallel as u32);
        let size = (sized, cores);
        self.fill_batch(ctx, name, family, tree, path, meter, size, &key, &mut batch)?;
        if batch.is_empty() && meter.cut_short() {
            return Ok((Some(ALLOWANCE_SPENT.into()), false));
        }
        if batch.is_empty() {
            return Ok((Some(format!("{name} printed no new checks to play")), false));
        }
        fs::create_dir_all(&self.settings.outputs)?;
        let count = batch.len().min(sized.unwrap_or(0).max(parallel * 128));
        // Once its checks' costs are known, a batch goes on with the family's next checks. A
        // saved check that needs more than one worker's share of the allowance gets a batch
        // without them, in which it can have more.
        let share_s = meter.left() / parallel as f64;
        let tops_up = nightly
            && !family.grows
            && !one_command(family)
            && batch.iter().all(|check| {
                costs
                    .seconds(&[&check.check])
                    .is_some_and(|needed| needed * SLACK <= share_s)
            });
        let shape = self.batch_shape(
            family,
            parallel,
            if tops_up { parallel } else { count },
            meter,
        );
        let batch = Mutex::new(batch);
        let queue = Queue::new(
            batch.lock().unwrap_or_else(PoisonError::into_inner)[..count].to_vec(),
            &shape,
            costs,
        );
        let started = self.clock.now();
        let until_s = meter.left() / shape.workers as f64;
        // Failures are played again after the batch, out of the same allowance.
        let left_s = |failed_s: f64| {
            until_s - failed_s / shape.workers as f64 - self.clock.now().seconds_since(started)
        };
        let more = || {
            let mut batch = batch.lock().unwrap_or_else(PoisonError::into_inner);
            if !tops_up || meter.expired() || crate::steps::stop_requested() {
                return Vec::new();
            }
            let asked = self.ask_next(ctx, name, family, tree, path, None);
            let more = asked.map_or_else(
                |error| {
                    eprintln!("ignite: {name} plays no further checks: {error}");
                    Vec::new()
                },
                |more| unseen(more, &batch),
            );
            batch.extend(more.iter().cloned());
            // The checks must outlive a stop, because `next` never prints them again.
            if let Err(error) =
                self.update(|state| state.batches.insert(key.clone(), batch.clone()))
            {
                eprintln!("ignite: the state file was not saved: {error}");
            }
            more
        };
        let groups = queue.play(shape.workers, &left_s, &more, |index, slice| {
            let (outcome, usage) =
                self.run_slice(ctx, job, family, tree, path, index, slice, shape.cores);
            if let Ok((done, _)) = &outcome
                && !done.is_empty()
            {
                crate::steps::step(format!(
                    "running {name}: {} checks finished",
                    queue.finished(done.len())
                ));
            }
            (outcome, usage)
        });
        let batch = batch.into_inner().unwrap_or_else(PoisonError::into_inner);
        let why = self.settle_batch(job, key, batch, queue, groups, result)?;
        Ok((why, used_saved_checks))
    }

    /// Asks the family's `next` command for checks until `batch` has the checks a batch sized by
    /// cost needs, or any at all, and saves them. `size` is that number, if the costs are known,
    /// and the cores `next` may use.
    #[allow(clippy::too_many_arguments)]
    fn fill_batch(
        &self,
        ctx: &Context,
        name: &str,
        family: &Family,
        tree: &TreeId,
        path: &Path,
        meter: &Meter,
        (sized, cores): (Option<usize>, u32),
        key: &str,
        batch: &mut Vec<NewCheck>,
    ) -> Result<()> {
        for _ in 0..MAX_ASKS {
            let missing = sized.unwrap_or(1).saturating_sub(batch.len());
            if missing == 0 || meter.expired() {
                break;
            }
            let wanted = sized.map(|_| (missing, cores));
            let more = match self.ask_next(ctx, name, family, tree, path, wanted) {
                Ok(more) => unseen(more, batch),
                Err(_) if batch.is_empty() && meter.cut_short() => break,
                Err(error) if batch.is_empty() => return Err(error),
                Err(error) => {
                    eprintln!("ignite: {name} runs a smaller batch: {error}");
                    break;
                }
            };
            if more.is_empty() {
                break;
            }
            batch.extend(more);
            self.update(|state| state.batches.insert(key.to_owned(), batch.clone()))?;
        }
        Ok(())
    }

    /// Records what became of the batch saved under `key`: the checks `played`, the failures
    /// among them and the costs. The checks that did not finish stay saved. Returns why the
    /// batch has no outcome, if none finished.
    fn settle_batch(
        &self,
        job: &Assignment,
        key: String,
        batch: Vec<NewCheck>,
        queue: Queue,
        groups: Vec<SliceResult>,
        result: &mut Completion,
    ) -> Result<Option<String>> {
        let name = &job.family;
        let nightly = job.ticket.is_some();
        let (costs, issued) = queue.into_parts();
        let mut played = HashSet::new();
        let (mut finds, mut why) = (Vec::new(), None);
        for group in groups {
            match group {
                Ok((done, found)) => {
                    played.extend(done.iter().map(NewCheck::identity));
                    finds.extend(found);
                }
                Err(error) => {
                    why.get_or_insert(error);
                }
            }
        }
        // If a nightly exploration batch ran without outside preemption and no check
        // reported (for example, a slow or crashing check hit its time limit), drop the
        // attempted checks from the saved batch so the next batch moves on to fresh work.
        let dropped = if played.is_empty()
            && nightly
            && !crate::steps::stop_requested()
            && why.as_deref() != Some("the machine stopped the command")
        {
            issued
        } else {
            HashSet::new()
        };
        let left: Vec<_> = batch
            .into_iter()
            .filter(|c| !played.contains(&c.identity()) && !dropped.contains(&c.identity()))
            .collect();
        let empty = played.is_empty();
        self.update(|state| {
            if left.is_empty() {
                state.batches.remove(&key);
            } else {
                state.batches.insert(key, left);
            }
            if nightly {
                state.costs.insert(name.clone(), costs);
            }
            if !empty {
                state.played.entry(name.clone()).or_default().extend(played);
            }
        })?;
        if empty {
            return Ok(why);
        }
        result.outcome = Some(if finds.is_empty() {
            Outcome::Pass
        } else {
            Outcome::Fail
        });
        result.finds = finds;
        Ok(None)
    }

    /// Drops any saved batch for `name` at an earlier commit: the hub moves a night's batches
    /// to the newest promoted commit, and the checks are drawn afresh there.
    fn drop_earlier_batches(&self, key: &str, name: &str) -> Result<()> {
        let earlier = |saved: &str| {
            saved != key
                && saved
                    .strip_prefix("audit:")
                    .and_then(|rest| rest.split_once(':'))
                    .is_some_and(|(_, family)| family == name)
        };
        if self.state().batches.keys().any(|saved| earlier(saved)) {
            self.update(|state| state.batches.retain(|saved, _| !earlier(saved)))?;
        }
        Ok(())
    }

    /// Runs one slice of an exploration batch and parses its JSONL results.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn run_slice(
        &self,
        ctx: &Context,
        job: &Assignment,
        family: &Family,
        tree: &TreeId,
        path: &Path,
        index: usize,
        batch: &[NewCheck],
        cores: u32,
    ) -> (SliceResult, Usage) {
        let command = family.run.as_deref().unwrap_or_default();
        let file = self
            .settings
            .outputs
            .join(format!("audit-{}-{index}.jsonl", job.id));
        let _ = fs::remove_file(&file);

        let names: Vec<_> = batch.iter().map(|c| &c.check).collect();
        let mut spec = self.command(
            adapters::jsonl_run(command, &names),
            path,
            vec![(adapters::RESULTS_ENV.to_owned(), file.display().to_string())],
            tree,
            family,
        );
        spec.cores = cores;
        let run = ctx.launcher.run(&spec);
        let text = fs::read_to_string(&file).unwrap_or_default();
        // A command cut short may have been inside the check of its last line.
        let reports = if run.hung || run.exit.is_none() {
            adapters::jsonl_results_cut_short(&text)
        } else {
            adapters::jsonl_results(&text)
        };
        let _ = fs::remove_file(file);
        let found = self.chunk_results(ctx, job, command, batch, &run, &reports);
        (found, run.usage)
    }

    /// The checks of one command of a batch that reported, and the failures among them, or
    /// why none did.
    fn chunk_results(
        &self,
        ctx: &Context,
        job: &Assignment,
        command: &str,
        batch: &[NewCheck],
        run: &RunResult,
        reports: &[adapters::Reported],
    ) -> SliceResult {
        if crate::supervise::ResultFile::ended_from_outside(&run.output) {
            return Err("the machine stopped the command".into());
        }
        // A command that exited 0 on its own finished, so a check it never reported was
        // skipped. On 2026-12-15 and 2026-12-16 `exhaust` listed 8 checks its `run` skipped
        // this way. Kept in the saved batch, they ran alone after every batch with a result,
        // and those runs used about 2000 CPU seconds a night without one. A skipped check is a
        // failure of the adapter, reported once, and is not offered again.
        let finished = run.exit == Some(0) && !run.hung;
        let (mut played, mut finds) = (Vec::new(), Vec::new());
        for item in batch {
            let output = match reports.iter().find(|r| r.check == item.check) {
                None if finished => Some(format!(
                    "`{command}` exited 0 without reporting this check, so the family's adapter \
                     skipped a check that its `next` listed.\n{}",
                    crate::idle::explore::tail(&run.output)
                )),
                // A command cut short may not have reached the check: it stays in the saved
                // batch.
                None => continue,
                Some(report) => match report.outcome {
                    Outcome::Fail => Some(crate::idle::explore::failure_text(
                        report,
                        &crate::idle::explore::tail(&run.output),
                    )),
                    Outcome::Pass => None,
                    // An incomplete check stays in the saved batch and is played again.
                    _ => continue,
                },
            };
            if let Some(output) = output {
                finds.push(ExplorationFind {
                    check: item.check.clone(),
                    machine: ctx.machine.clone(),
                    host: self.settings.hostname.clone(),
                    commit: job.commit.clone(),
                    replay: adapters::jsonl_run(command, &[&item.check]).join(" "),
                    output,
                    recheck: None,
                });
            }
            played.push(item.clone());
        }
        if played.is_empty() {
            return Err(if run.hung {
                let check = &batch[0].check;
                let reason = if batch.len() == 1 {
                    format!("time limit before a result from {check}")
                } else {
                    format!(
                        "time limit (first listed of {} checks: {check})",
                        batch.len()
                    )
                };
                crate::idle::nightly_tally::bound_reason(&reason)
            } else if run.exit.is_none() {
                "the command did not start, or a signal ended it before any check finished".into()
            } else {
                format!(
                    "the command exited with {:?} and reported none of its {} checks",
                    run.exit,
                    batch.len()
                )
            });
        }
        Ok((played, finds))
    }
}

/// `more` without the checks already in `batch`.
fn unseen(more: Vec<NewCheck>, batch: &[NewCheck]) -> Vec<NewCheck> {
    let seen: HashSet<_> = batch.iter().map(NewCheck::identity).collect();
    more.into_iter()
        .filter(|check| !seen.contains(&check.identity()))
        .collect()
}

fn names(checks: &[NewCheck]) -> Vec<&CheckName> {
    checks.iter().map(|c| &c.check).collect()
}

/// The checks of a batch that no command has taken yet, which its workers share so that one
/// slow check does not leave the other cores idle.
pub(super) struct Queue {
    slice: usize,
    shared: Mutex<Shared>,
}

struct Shared {
    pending: VecDeque<NewCheck>,
    /// The identities of the checks given to commands.
    issued: HashSet<String>,
    /// No further check is worth asking for.
    dry: bool,
    /// Seconds the failures found so far take to play again.
    failed_s: f64,
    finished: usize,
    costs: Costs,
}

impl Queue {
    pub(super) fn new(checks: Vec<NewCheck>, shape: &Shape, costs: Costs) -> Self {
        let count = checks.len();
        let slice = match shape.slice {
            Some(size) => size.max(1),
            None if shape.workers == 1 => count.max(1),
            None => (count / (shape.workers * 4)).clamp(1, 4),
        };
        Self {
            slice,
            shared: Mutex::new(Shared {
                pending: checks.into(),
                issued: HashSet::new(),
                dry: false,
                failed_s: 0.,
                finished: 0,
                costs,
            }),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Shared> {
        self.shared.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Counts `done` more finished checks and returns how many the batch has finished.
    fn finished(&self, done: usize) -> usize {
        let mut shared = self.lock();
        shared.finished += done;
        shared.finished
    }

    /// The family's costs with this batch's, and the identities of the checks that were run.
    fn into_parts(self) -> (Costs, HashSet<String>) {
        let shared = self
            .shared
            .into_inner()
            .unwrap_or_else(PoisonError::into_inner);
        (shared.costs, shared.issued)
    }

    /// The next checks for a worker: the first in the queue that are expected to end in time,
    /// or none when nothing is. The checks a worker takes `first`, and those of a kind never
    /// measured, are always taken, so a check that takes longer than measured still gets its
    /// turn.
    fn take(
        &self,
        first: bool,
        left_s: &dyn Fn(f64) -> f64,
        more: &dyn Fn() -> Vec<NewCheck>,
    ) -> Option<Vec<NewCheck>> {
        let mut shared = self.lock();
        let left = left_s(shared.failed_s);
        let room = shared
            .costs
            .shortest()
            .is_none_or(|needed| needed * SLACK <= left);
        if shared.pending.is_empty() && !shared.dry && room {
            let found = more();
            shared.dry = found.is_empty();
            shared.pending.extend(found);
        }
        shared.pending.make_contiguous();
        let checks = shared.pending.as_slices().0;
        let start = (0..checks.len()).step_by(self.slice).find(|&start| {
            let slice = &checks[start..(start + self.slice).min(checks.len())];
            first
                || shared
                    .costs
                    .seconds(&names(slice))
                    .is_none_or(|needed| needed * SLACK <= left)
        })?;
        let end = (start + self.slice).min(shared.pending.len());
        let taken: Vec<_> = shared.pending.drain(start..end).collect();
        shared.issued.extend(taken.iter().map(NewCheck::identity));
        Some(taken)
    }

    fn record(&self, slice: &[NewCheck], found: &SliceResult, usage: &Usage) {
        let mut shared = self.lock();
        let (done, failed) = found
            .as_ref()
            .map_or((0, &[][..]), |(done, finds)| (done.len(), finds));
        shared.costs.record(&names(slice), done, usage);
        let again: Vec<_> = failed.iter().map(|find| &find.check).collect();
        shared.failed_s += shared.costs.seconds(&again).unwrap_or(0.);
    }

    /// Plays the queue with `workers` commands at once and returns each worker's result.
    /// `left_s` gives the seconds until the batch must end, less those needed to play failures
    /// that take the given time again. `more` gives the family's next checks when the queue is
    /// empty.
    pub(super) fn play<F>(
        &self,
        workers: usize,
        left_s: &(dyn Fn(f64) -> f64 + Sync),
        more: &(dyn Fn() -> Vec<NewCheck> + Sync),
        play: F,
    ) -> Vec<SliceResult>
    where
        F: Fn(usize, &[NewCheck]) -> (SliceResult, Usage) + Sync,
    {
        let activity = crate::steps::current();
        std::thread::scope(|scope| {
            let workers: Vec<_> = (0..workers)
                .map(|i| {
                    let play = &play;
                    let activity = activity.clone();
                    scope.spawn(move || {
                        let _entered = activity.as_ref().map(crate::steps::Activity::enter);
                        let (mut done, mut found, mut error) = (Vec::new(), Vec::new(), None);
                        let mut first = true;
                        while let Some(slice) = self.take(first, left_s, more) {
                            first = false;
                            let (result, usage) = play(i, &slice);
                            self.record(&slice, &result, &usage);
                            match result {
                                Ok((slice_done, slice_found)) => {
                                    let partial = slice_done.len() < slice.len();
                                    done.extend(slice_done);
                                    found.extend(slice_found);
                                    if partial {
                                        break;
                                    }
                                }
                                Err(err) => {
                                    error = Some(err);
                                    break;
                                }
                            }
                        }
                        match error {
                            Some(err) if done.is_empty() => Err(err),
                            _ => Ok((done, found)),
                        }
                    })
                })
                .collect();
            workers
                .into_iter()
                .map(|worker| {
                    worker
                        .join()
                        .unwrap_or_else(|_| Err("a batch thread panicked".into()))
                })
                .collect()
        })
    }
}
