//! Master-only audits use the supervised build and check paths. A queued grant, a
//! missing tree or a cached verdict never stands in for a result.

use std::path::Path;

use ignite_core::explore::{Assignment, AuditRequest, Completion};
use ignite_core::ids::{TicketId, TreeId};
use ignite_core::manifest::{Adapter, Family, Kind};
use ignite_core::protocol::client::Request;
use ignite_core::protocol::cloud::MAX_CLOUD_BODY;
use ignite_core::protocol::hub::{ExplorationFind, RunStage};
use ignite_core::protocol::{Class, Outcome};
use ignite_core::traits::{Error, Reserve, Result};

use super::{Idle, IdleJob, JobRunner};
use crate::checks::RunOptions;
use crate::cloud_trees::{CloudLandTrees, NightlyCheckout};
use crate::server::Context;

mod costs;
mod fresh;
mod meter;
mod outlast;
mod play;
mod recheck;

pub(super) use costs::Costs;
use outlast::unanswered;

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

/// Whether the hub will answer a result the same way every time it is sent: it is malformed
/// or too large, or its assignment is unknown. The fleet client begins such an error with the
/// status and the cloud client says which status the hub answered.
fn refused_for_good(error: &Error) -> bool {
    let unknown = error.to_string().contains("unknown audit assignment");
    let body = matches!(error, Error::Invalid(message) if ["400", "413", "422"]
    .iter()
    .any(|status| {
        message.starts_with(&format!("{status} "))
            || message.contains(&format!("answered {status}:"))
    }));
    unknown || body
}

/// What one scheduled audit run did.
pub(crate) struct Ran {
    pub cpu_s: f64,
    pub outcome: Option<Outcome>,
    pub why: Option<String>,
    pub stopped: bool,
    pub used_saved_checks: bool,
    /// The checks that failed, when `outcome` says the run found failures.
    pub failed: Vec<String>,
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
    /// The caller checked operator stops, disk pressure and that no train verifies here. Only scheduled work bypasses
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
            eprintln!("ignite: audit debt exceeds 24 hours.");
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
        let ticket = checkout.ticket().clone();
        let request = AuditRequest::Nightly {
            ticket: ticket.clone(),
        };
        let started = self.clock.now();
        let mut tally = super::nightly_tally::NightlyTally::default();
        let mut consecutive_no_result = 0;
        // An earlier command may have ended while the hub was not answering, with its last
        // batch's result saved. The hub gives no new batch before it has that result.
        if let Err(error) = self.outlast(started, || self.flush_audit(ctx)) {
            return unanswered(checkout, error, &tally);
        }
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
            let reply = match self.outlast(started, || ctx.hub.audit_work(&request)) {
                Ok(reply) => reply,
                Err(error) => return unanswered(checkout, error, &tally),
            };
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
            let ran = self.run_assignment(ctx, &job, Some(checkout));
            let elapsed = self.clock.now().seconds_since(assignment_started);
            let sent = self.outlast(started, || self.flush_audit(ctx));
            let ran = ran?;
            tally.record(&ran, job.matrix.is_none().then_some(elapsed));
            if let Err(error) = sent {
                return unanswered(checkout, error, &tally);
            }
            let Some(outcome) = ran.outcome else {
                // The few CPU seconds left would only cut the next batch's `next` again.
                if ran.why.as_deref() == Some(meter::ALLOWANCE_SPENT) {
                    return Ok((
                        true,
                        format!("Finished: allowance spent. {}.", tally.summary()),
                    ));
                }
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
                    format!(
                        "failures found{}",
                        super::nightly_tally::named(&ran.failed, ": ")
                    )
                } else {
                    "passed".into()
                },
                ran.cpu_s,
                tally.charged_s
            ));
        }
    }

    /// Sends the finished batch's result that waits to reach the hub, if one does. It is cut
    /// to the smallest limit of any hub listener first, which also sends a result saved too
    /// large. A result the hub will always refuse is dropped, since it would otherwise block
    /// every later batch.
    pub(super) fn flush_audit(&self, ctx: &Context) -> Result<()> {
        let pending = self.state().pending_audit.clone();
        if let Some(mut done) = pending {
            done.fit(usize::try_from(MAX_CLOUD_BODY).unwrap_or(usize::MAX));
            let id = done.id;
            match ctx.hub.audit_work(&AuditRequest::Finish(done)) {
                Ok(_) => {}
                Err(error) if refused_for_good(&error) => {
                    eprintln!("ignite: dropped the result of audit run {id}: {error}");
                }
                Err(error) => return Err(error),
            }
            self.update(|state| state.pending_audit = None)?;
        }
        Ok(())
    }

    /// Runs one assignment and saves its result. A fleet daemon's own audit is also reported
    /// here. `nightly_batches` reports a nightly ticket's, because it waits for a hub that does
    /// not answer.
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
        let failed = super::nightly_tally::failed_checks(&result);
        self.update(|state| {
            state.pending_audit = Some(result);
            // A landing that stopped this run to take its tree builds there for minutes, and
            // the next audit would only stop again at once.
            if stopped && job.ticket.is_none() {
                state.scheduled_wait = Some(self.clock.now().plus_seconds(NO_TREE_WAIT_S));
            }
        })?;
        if job.ticket.is_none() {
            self.flush_audit(ctx)?;
        }
        let (_, used_saved_checks) = ran?;
        Ok(Ran {
            cpu_s,
            outcome,
            why: why.filter(|_| outcome.is_none()),
            stopped,
            used_saved_checks,
            failed,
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
                        found,
                        total,
                        failed,
                        incomplete,
                        ..
                    } = &report
                    {
                        let answered = passed.saturating_add(*found) == *total;
                        let complete = incomplete.is_none() && *total > 0 && answered;
                        result.outcome = if failed.is_some() || (complete && *found > 0) {
                            Some(Outcome::Fail)
                        } else if complete {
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
}
