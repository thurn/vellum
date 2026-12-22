//! Master-only audits use the supervised build and check paths. A queued grant, a
//! missing tree or a cached verdict never stands in for a result.

use std::fs;
use std::path::Path;

use ignite_core::explore::{Assignment, AuditRequest, Completion};
use ignite_core::ids::{TicketId, TreeId};
use ignite_core::manifest::{Adapter, Family, Kind};
use ignite_core::protocol::client::Request;
use ignite_core::protocol::hub::{ExplorationFind, RunStage};
use ignite_core::protocol::{Class, Outcome};
use ignite_core::traits::{Error, Reserve, Result};

use super::{Idle, IdleJob, JobRunner};
use crate::checks::{RunOptions, adapters};
use crate::cloud_trees::{CloudLandTrees, NightlyCheckout};
use crate::server::Context;

mod fresh;
mod meter;
mod recheck;

/// How long the idle loop waits to ask for another scheduled audit after one found no free
/// landing tree, or was stopped so that a landing could take its tree.
const NO_TREE_WAIT_S: f64 = 300.0;

/// How long `ignite audit --nightly` asks for new batches. A cloud session stops a command
/// after 2 hours, and on 2026-12-13 the `oracle-generated` audit ran 26 batches in that time
/// and was stopped before it printed anything. A batch already running when this passes
/// finishes first, and a nightly batch is at most 1800 CPU seconds on four cores.
const NIGHTLY_WALL_S: f64 = 75.0 * 60.0;

/// How many consecutive nightly exploration batches may end without a result (for example,
/// when a single slow or crashing check times out before reporting) before the audit stops
/// rather than burning its allowance on a broken environment.
const MAX_CONSECUTIVE_NO_RESULT: usize = 3;

/// What one scheduled audit run did.
pub(crate) struct Ran {
    pub cpu_s: f64,
    pub outcome: Option<Outcome>,
    pub why: Option<String>,
    pub stopped: bool,
    pub used_saved_checks: bool,
}

pub(crate) fn audit_options() -> RunOptions {
    RunOptions {
        verb: "audit".into(),
        class: Class::Idle,
        stage: RunStage::Other,
        rerun: true,
        ticket: None,
        session: None,
        reserve: Some(Reserve::Audit),
    }
}

impl Idle {
    /// The caller checked operator stops and disk pressure. Only scheduled work bypasses
    /// the quiet-machine condition. The scheduler can still stop it to admit a repair.
    pub(crate) fn drive_scheduled(
        &self,
        ctx: &Context,
        runner: &dyn JobRunner,
        cores: u32,
    ) -> Result<bool> {
        self.refresh();
        self.flush_audit(ctx)?;
        let state = self.state();
        if state.journal.is_some()
            || !ctx.config.audits.enabled()
            || state
                .scheduled_wait
                .is_some_and(|until| self.clock.now() < until)
        {
            return Ok(false);
        }
        let request = AuditRequest::Poll {
            master: Self::verified(ctx)?,
            os: self.settings.os,
            cores,
            available: self.exploration_families(),
        };
        let reply = ctx.hub.audit_work(&request)?;
        if reply.overdue {
            eprintln!("ignite: audit debt exceeds 24 hours. Gate relaxation is suspended.");
        }
        let Some(job) = reply.assigned else {
            return Ok(false);
        };
        self.launch_job(runner, &IdleJob::Scheduled(Box::new(job)))?;
        Ok(true)
    }

    /// The checkout must belong to this ticket. Each new batch needs a fresh allocation
    /// from the shared nightly balance. The reply's exit status is a failure when the hub
    /// gave no work without the allocation being finished, or a batch ended without a
    /// result, and the text says why.
    pub(super) fn nightly(&self, ctx: &Context, req: &Request) -> Result<(bool, String)> {
        let Some(id) = req.args.get(1) else {
            return Err(Error::Invalid("missing nightly ticket".into()));
        };
        let ticket = TicketId::new(id.clone()).map_err(|e| Error::Invalid(e.to_string()))?;
        let Some((checkout, tree)) = self.checkout.get().zip(ctx.tree.as_ref()) else {
            return Err(Error::Invalid(
                "nightly work requires its leased checkout".into(),
            ));
        };
        if ctx
            .machine
            .as_str()
            .starts_with(ignite_core::config::CLOUD_MACHINE_PREFIX)
        {
            return self.run_nightly(ctx, checkout, tree, &ticket);
        }

        // A fleet machine can run several nightly tickets alongside its persistent
        // audits. Give each leased tree its own job lock, saved batch and pending
        // completion so the jobs neither serialize nor overwrite one another.
        let mut settings = self.settings.clone();
        settings.state.set_file_name(format!("nightly-{tree}.json"));
        let worker = Self::new(
            settings,
            self.clock.clone(),
            self.host.clone(),
            self.rerun.clone(),
        )?;
        // Only the cloud checkout shares a lock with landings. Fleet tickets
        // have separate trees and must be able to run at the same time.
        let checkout = CloudLandTrees::new(checkout.inner.clone());
        worker.run_nightly(ctx, &checkout, tree, &ticket)
    }

    fn run_nightly(
        &self,
        ctx: &Context,
        trees: &CloudLandTrees,
        tree: &TreeId,
        ticket: &TicketId,
    ) -> Result<(bool, String)> {
        let _work = self.work()?;
        trees.with_nightly(tree, ticket, |checkout| self.nightly_batches(ctx, checkout))
    }

    fn nightly_batches(
        &self,
        ctx: &Context,
        checkout: &mut NightlyCheckout<'_>,
    ) -> Result<(bool, String)> {
        // A session can start with an older policy than the one that funded its matrix.
        // Read the committed schedule policy on the staging tip so audit debt does not
        // hide the active matrix budget.
        let mut current = ctx.clone();
        crate::manifests::refresh_schedule_policy(&mut current);
        let ctx = &current;
        self.flush_audit(ctx)?;
        let ticket = checkout.ticket().clone();
        let request = AuditRequest::Nightly {
            ticket: ticket.clone(),
        };
        let started = self.clock.now();
        let mut tally = super::nightly_tally::NightlyTally::default();
        let mut consecutive_no_result = 0;
        loop {
            if crate::steps::stop_requested() {
                return Ok((false, format!("Stopped: {}.", tally.summary())));
            }
            if self.clock.now().seconds_since(started) >= NIGHTLY_WALL_S {
                checkout.keep_pin();
                return Ok((
                    true,
                    format!(
                        "Unfinished: {}. The command stops asking for batches after {} minutes so that it ends before the 2-hour limit on a cloud command. Run `ignite audit --nightly {}` again to continue.",
                        tally.summary(),
                        NIGHTLY_WALL_S / 60.,
                        ticket
                    ),
                ));
            }
            let reply = ctx.hub.audit_work(&request)?;
            let Some(job) = reply.assigned else {
                if let Some(why) = reply.declined {
                    return Ok((false, format!("Not run: {why}. {}.", tally.summary())));
                }
                return Ok((
                    true,
                    format!(
                        "Finished: nothing is left of this allocation. {}. The fleet has {:.0} CPU seconds of the nightly budget unspent.",
                        tally.summary(),
                        reply.nightly_shortfall_s
                    ),
                ));
            };
            crate::steps::step(format!(
                "batch {} of {} starting ({:.0} CPU seconds charged so far)",
                tally.batches + 1,
                job.family,
                tally.charged_s
            ));
            let assignment_started = self.clock.now();
            let ran = self.run_assignment(ctx, &job, Some(checkout))?;
            let elapsed = self.clock.now().seconds_since(assignment_started);
            tally.record(&ran, job.matrix.is_none().then_some(elapsed));
            let Some(outcome) = ran.outcome else {
                if job.matrix.is_none() && !ran.stopped {
                    consecutive_no_result += 1;
                    if consecutive_no_result < MAX_CONSECUTIVE_NO_RESULT {
                        crate::steps::step(format!(
                            "batch of {} ended without a result after {:.0} CPU seconds ({}); continuing",
                            job.family,
                            ran.cpu_s,
                            ran.why.as_deref().unwrap_or("no reason recorded")
                        ));
                        continue;
                    }
                }
                return Ok((
                    false,
                    format!(
                        "No result: a batch of {} ended without a result after {:.0} CPU seconds: {}. {}.",
                        job.family,
                        ran.cpu_s,
                        ran.why.as_deref().unwrap_or("no reason recorded"),
                        tally.summary()
                    ),
                ));
            };
            consecutive_no_result = 0;
            crate::steps::step(format!(
                "batch {} of {}: {}, {:.0} CPU seconds; {:.0} CPU seconds charged so far",
                tally.batches,
                job.family,
                if outcome == Outcome::Fail {
                    "failures found"
                } else {
                    "passed"
                },
                ran.cpu_s,
                tally.charged_s
            ));
        }
    }

    fn flush_audit(&self, ctx: &Context) -> Result<()> {
        let pending = self.state().pending_audit.clone();
        if let Some(done) = pending {
            ctx.hub.audit_work(&AuditRequest::Finish(done))?;
            self.update(|state| state.pending_audit = None)?;
        }
        Ok(())
    }

    pub(super) fn run_assignment(
        &self,
        ctx: &Context,
        job: &Assignment,
        mut checkout: Option<&mut NightlyCheckout<'_>>,
    ) -> Result<Ran> {
        let mut result = Completion {
            id: job.id,
            cpu_s: 0.,
            outcome: None,
            finds: Vec::new(),
            report: None,
            stopped: false,
        };
        let (measured, meter) = meter::measure(ctx, job, self.parallel(job));
        let ran = self.run_pinned(&measured, job, checkout.as_deref_mut(), &meter, &mut result);
        if matches!(ran, Ok((None, _)))
            && let Err(error) = self.recheck(&measured, job, checkout, &meter, &mut result.finds)
        {
            // The finds are reported without a recheck, and the hub files them as before.
            eprintln!("ignite: the batch's failures were not played again: {error}");
        }
        result.cpu_s = meter.seconds();
        let mut why = match &ran {
            Ok((why, _)) => why.clone(),
            Err(error) => Some(error.to_string()),
        };
        if ran.is_err() {
            result.outcome = None;
            result.finds.clear();
            result.report = None;
        }
        result.stopped = result.outcome.is_none() && crate::steps::stop_requested();
        let stopped = result.stopped;
        if stopped {
            why.get_or_insert_with(|| "the machine stopped the run".into());
        }
        let outcome = result.outcome.filter(|_| result.cpu_s > 0.);
        if result.outcome.is_some() && outcome.is_none() {
            why = Some("the run used no measured CPU time".into());
        }
        let cpu_s = result.cpu_s;
        self.update(|state| {
            state.pending_audit = Some(result);
            // A landing that stopped this run to take its tree builds there for minutes, and
            // the next audit would only stop again at once.
            if stopped && job.ticket.is_none() {
                state.scheduled_wait = Some(self.clock.now().plus_seconds(NO_TREE_WAIT_S));
            }
        })?;
        self.flush_audit(ctx)?;
        let (_, used_saved_checks) = ran?;
        Ok(Ran {
            cpu_s,
            outcome,
            why: why.filter(|_| outcome.is_none()),
            stopped,
            used_saved_checks,
        })
    }

    /// Runs the job and returns any reason it has no outcome and whether it used saved checks.
    fn run_pinned(
        &self,
        ctx: &Context,
        job: &Assignment,
        checkout: Option<&mut NightlyCheckout<'_>>,
        meter: &meter::Meter,
        result: &mut Completion,
    ) -> Result<(Option<String>, bool)> {
        if job.ticket.as_ref() != checkout.as_deref().map(NightlyCheckout::ticket) {
            return Err(Error::Invalid(
                "audit assignment does not match its checkout".into(),
            ));
        }
        if let Some(checkout) = checkout {
            // The hub gives each exploration batch the newest promoted commit, which a session
            // that cloned hours ago may not have.
            ctx.git.fetch_commit(&job.commit)?;
            return checkout.on_master(&job.commit, job.matrix.is_none(), |tree, path| {
                if let Some(matrix) = &job.matrix {
                    let report = self.rerun.matrix(ctx, tree, matrix)?;
                    let mut why = None;
                    if let ignite_core::tipround::native::Request::Report {
                        passed,
                        total,
                        failed,
                        incomplete,
                        ..
                    } = &report
                    {
                        result.outcome = if failed.is_some() {
                            Some(Outcome::Fail)
                        } else if incomplete.is_none() && *total > 0 && passed == total {
                            Some(Outcome::Pass)
                        } else {
                            why = Some(incomplete.clone().unwrap_or_else(|| {
                                format!("{passed} of {total} checks of the matrix passed")
                            }));
                            None
                        };
                    }
                    result.report = Some(report);
                    return Ok((why, false));
                }
                self.play_batch(ctx, job, tree, path, meter, result)
            });
        }
        // A funded audit may take the last free landing tree: a landing or a tip round that
        // then needs it stops the audit, whose run ends without a result and leaves its CPU
        // unpaid. Leaving one tree free kept the audits from running at all on a machine whose
        // tip round keeps one of its two landing trees.
        let Some((tree, path)) = self.host.lease_preemptible(&job.commit)? else {
            // Every landing tree can be busy for minutes at a time. On 2026-12-13 cygnus asked
            // for an audit every 30 seconds for hours, and nearly all of 469 found no tree,
            // each in a verb process that ran nothing, while the idle work that keeps a tree
            // built waited behind them.
            let until = self.clock.now().plus_seconds(NO_TREE_WAIT_S);
            self.update(|state| state.scheduled_wait = Some(until))?;
            return Ok((Some("no landing tree was free".into()), false));
        };
        let ran = if let Some(key) = &job.omitted {
            if let Some((outcome, output)) = self.rerun.omitted(ctx, &tree, key) {
                result.outcome = Some(outcome);
                if outcome == Outcome::Fail {
                    result.finds.push(ExplorationFind {
                        check: key.check.clone(),
                        machine: ctx.machine.clone(),
                        host: self.settings.hostname.clone(),
                        commit: job.commit.clone(),
                        replay: format!("ignite test --rerun {}", key.check),
                        output,
                        recheck: None,
                    });
                }
                Ok((None, false))
            } else {
                Ok((Some(format!("{} did not run", key.check)), false))
            }
        } else {
            self.play_batch(ctx, job, &tree, &path, meter, result)
        };
        let released = self
            .host
            .release(&tree, result.outcome.is_some().then_some(&job.commit));
        let why = ran?;
        released?;
        Ok(why)
    }

    // At the highest possible four-family share (55%), the busiest worker
    // can spend up to 33 CPU hours between 9 PM and 6 AM on four cores.
    // Use the machine's shared schedulable cores (`Limits::cores`), not
    // `max_per_command()` (which is 2 on a 4-core cloud container).
    fn parallel(&self, job: &Assignment) -> u32 {
        if job.ticket.is_some() && job.matrix.is_none() {
            self.settings.shared_cores.clamp(1, 4)
        } else {
            1
        }
    }

    /// Worker count, per-command core request, optional fixed slice size, and meter parallelism
    /// for a batch. Growing families run as few commands as `Limits::max_per_command` allows to
    /// reach `parallel` cores. Families holding a shared resource run one command at a time, so
    /// one worker gets `family.cores` instead of queuing extra threads behind the resource lock.
    fn batch_shape(
        &self,
        family: &Family,
        parallel: usize,
        count: usize,
        meter: &meter::Meter,
    ) -> (usize, u32, Option<usize>) {
        let (workers, cores, slice) = if family.grows {
            let per_cmd = self.settings.cores.max(1) as usize;
            let workers = parallel.div_ceil(per_cmd).min(count).max(1);
            let cores = parallel.div_ceil(workers).min(per_cmd).min(count).max(1) as u32;
            (workers, cores, Some(count.div_ceil(workers)))
        } else if !family.resources.is_empty() {
            let per_cmd = self.settings.cores.max(1) as usize;
            let wanted = family.cores.map_or(1, |c| c.max(1) as usize);
            let cores = wanted.min(parallel).min(per_cmd).min(count).max(1) as u32;
            (1, cores, None)
        } else {
            (parallel.min(count).max(1), 1, None)
        };
        // Size the per-command wall-clock cap to the total cores this batch can use, so a
        // leftover single check gets the full batch allowance instead of a quarter of it.
        meter.set_parallel(
            (workers as u32)
                .saturating_mul(cores)
                .min(count as u32)
                .max(1),
        );
        (workers, cores, slice)
    }

    // Deferred native coverage is independent of eligibility for this direct
    // run on a supported platform.
    fn audit_family(&self, ctx: &Context, path: &Path, name: &str) -> Result<Family> {
        let manifest = crate::manifests::in_tree(path, &ctx.config.repository.checks)
            .map_err(Error::Invalid)?
            .map_or_else(|| self.settings.manifest.get(), std::sync::Arc::new);

        let family = manifest
            .families
            .get(name)
            .map(|d| d.family.clone())
            .filter(|f| {
                f.kind == Kind::Exploration
                    && f.adapter == Adapter::Jsonl
                    && f.next.is_some()
                    && f.platforms.supports(self.settings.os)
            })
            .ok_or_else(|| Error::Invalid(format!("{name} cannot explore on this host")))?;
        Ok(family)
    }

    /// Plays the next batch, returning any reason it has no outcome and whether it used saved
    /// checks. A command stopped at its time limit keeps the results of the checks it
    /// finished, and the checks it did not reach stay first in the saved batch. On 2026-12-13
    /// the nightly `exhaust` and `fuzz` batches built their products out of the same
    /// allowance, so each command's share of what was left ran out mid-batch. Every finished
    /// check was then thrown away, and 3878 CPU seconds produced no result.
    fn play_batch(
        &self,
        ctx: &Context,
        job: &Assignment,
        tree: &TreeId,
        path: &Path,
        meter: &meter::Meter,
        result: &mut Completion,
    ) -> Result<(Option<String>, bool)> {
        use super::state::NewCheck;

        let name = &job.family;
        let family = &self.audit_family(ctx, path, name)?;
        self.rerun.prepare_audit(ctx, tree, name, &family.needs)?;
        if let Some(why) = self.freshen(ctx, family, tree, path, meter)? {
            return Ok((Some(why), false));
        }
        let key = format!("audit:{}:{name}", job.commit);
        self.drop_earlier_batches(&key, name)?;
        let saved = self.state().batches.get(&key).cloned();
        let used_saved_checks = saved.is_some();
        let batch = if let Some(saved) = saved {
            saved
        } else {
            if meter.expired() {
                return Ok((Some("the nightly allocation expired".into()), false));
            }
            let batch = self.ask_next(ctx, name, family, tree, path)?;
            if batch.is_empty() {
                return Ok((Some(format!("{name} printed no new checks to play")), false));
            }
            self.update(|state| state.batches.insert(key.clone(), batch.clone()))?;
            batch
        };
        fs::create_dir_all(&self.settings.outputs)?;
        let parallel = self.parallel(job) as usize;
        let count = batch.len().min(parallel * 128);
        let (workers, cores, slice) = self.batch_shape(family, parallel, count, meter);
        let completed = std::sync::atomic::AtomicUsize::new(0);
        let (groups, issued) = play_slices(&batch[..count], workers, slice, |index, slice| {
            let outcome = self.run_slice(ctx, job, family, tree, path, index, slice, cores);
            if let Ok((done, _)) = &outcome
                && !done.is_empty()
            {
                let finished = completed
                    .fetch_add(done.len(), std::sync::atomic::Ordering::Relaxed)
                    + done.len();
                crate::steps::step(format!(
                    "running {name}: {finished}/{count} checks finished"
                ));
            }
            outcome
        });
        let mut played = std::collections::HashSet::new();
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
        if played.is_empty() {
            // If a nightly exploration batch ran without outside preemption and no check
            // reported (for example, a slow or crashing check hit its time limit), drop the
            // attempted checks from the saved batch so the next batch moves on to fresh work.
            if job.ticket.is_some()
                && !crate::steps::stop_requested()
                && why.as_deref() != Some("the machine stopped the command")
            {
                let rest = batch[issued..].to_vec();
                self.update(|state| {
                    if rest.is_empty() {
                        state.batches.remove(&key);
                    } else {
                        state.batches.insert(key, rest);
                    }
                })?;
            }
            return Ok((why, used_saved_checks));
        }
        result.outcome = Some(if finds.is_empty() {
            Outcome::Pass
        } else {
            Outcome::Fail
        });
        result.finds = finds;
        let left: Vec<_> = batch
            .iter()
            .filter(|c| !played.contains(&c.identity()))
            .cloned()
            .collect();
        self.update(|state| {
            if left.is_empty() {
                state.batches.remove(&key);
            } else {
                state.batches.insert(key, left);
            }
            state.played.entry(name.clone()).or_default().extend(played);
        })?;
        Ok((None, used_saved_checks))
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
    fn run_slice(
        &self,
        ctx: &Context,
        job: &Assignment,
        family: &Family,
        tree: &TreeId,
        path: &Path,
        index: usize,
        batch: &[super::state::NewCheck],
        cores: u32,
    ) -> SliceResult {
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
        self.chunk_results(ctx, job, command, batch, &run, &reports)
    }

    /// The checks of one command of a batch that reported, and the failures among them, or
    /// why none did.
    fn chunk_results(
        &self,
        ctx: &Context,
        job: &Assignment,
        command: &str,
        batch: &[super::state::NewCheck],
        run: &ignite_core::traits::RunResult,
        reports: &[adapters::Reported],
    ) -> std::result::Result<(Vec<super::state::NewCheck>, Vec<ExplorationFind>), String> {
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
                    super::explore::tail(&run.output)
                )),
                // A command cut short may not have reached the check: it stays in the saved
                // batch.
                None => continue,
                Some(report) => match report.outcome {
                    Outcome::Fail => Some(super::explore::failure_text(
                        report,
                        &super::explore::tail(&run.output),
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
                super::nightly_tally::bound_reason(&reason)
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

type SliceResult = std::result::Result<(Vec<super::state::NewCheck>, Vec<ExplorationFind>), String>;

/// Distributes `batch` across up to `parallel` worker threads in small slices so that one slow
/// check does not leave the other cores idle behind a static chunk barrier.
/// Returns each worker's result and the number of checks sent to commands.
fn play_slices<F>(
    batch: &[super::state::NewCheck],
    parallel: usize,
    slice_size: Option<usize>,
    play: F,
) -> (Vec<SliceResult>, usize)
where
    F: Fn(usize, &[super::state::NewCheck]) -> SliceResult + Sync,
{
    let count = batch.len();
    let workers_n = parallel.min(count);
    let slice = match slice_size {
        Some(size) => size.max(1),
        None if workers_n == 1 => count,
        None => (count / (workers_n * 4)).clamp(1, 4),
    };
    let next = std::sync::atomic::AtomicUsize::new(0);
    let activity = crate::steps::current();
    let groups = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..workers_n)
            .map(|i| {
                let next = &next;
                let play = &play;
                let activity = activity.clone();
                scope.spawn(move || {
                    let _entered = activity.as_ref().map(crate::steps::Activity::enter);
                    let (mut done, mut found, mut error) = (Vec::new(), Vec::new(), None);
                    loop {
                        let start = next.fetch_add(slice, std::sync::atomic::Ordering::Relaxed);
                        if start >= count {
                            break;
                        }
                        let end = (start + slice).min(count);
                        match play(i, &batch[start..end]) {
                            Ok((slice_done, slice_found)) => {
                                let partial = slice_done.len() < end - start;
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
                    if done.is_empty()
                        && let Some(err) = error
                    {
                        return Err(err);
                    }
                    Ok((done, found))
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
    });
    // Workers claim consecutive slices. A worker looking for more work can advance the
    // cursor past the end of the batch.
    (groups, next.into_inner().min(count))
}
