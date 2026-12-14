//! Master-only audits use the supervised build and check paths. A queued grant, a
//! missing tree or a cached verdict never stands in for a result.

use std::fs;
use std::path::Path;

use ignite_core::explore::{Assignment, AuditRequest, Completion};
use ignite_core::ids::TreeId;
use ignite_core::manifest::{Adapter, Family, Kind};
use ignite_core::protocol::client::Request;
use ignite_core::protocol::hub::{ExplorationFind, RunStage};
use ignite_core::protocol::{Class, Outcome};
use ignite_core::traits::{Error, Reserve, Result};

use super::{Idle, IdleJob, JobRunner};
use crate::checks::{RunOptions, adapters};
use crate::server::Context;

mod meter;

/// How long the idle loop waits to ask for another scheduled audit after one found no free
/// landing tree, or was stopped so that a landing could take its tree.
const NO_TREE_WAIT_S: f64 = 300.0;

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

    /// The work token names the same ticket. Each new batch needs a fresh allocation
    /// from the shared nightly balance. A stopped container leaves its shortfall visible.
    pub(super) fn nightly(&self, ctx: &Context, req: &Request) -> Result<String> {
        let Some(id) = req.args.get(1) else {
            return Err(Error::Invalid("missing nightly ticket".into()));
        };
        if !ctx
            .machine
            .as_str()
            .starts_with(ignite_core::config::CLOUD_MACHINE_PREFIX)
        {
            return Err(Error::Invalid(
                "nightly exploration needs a cloud session".into(),
            ));
        }
        let ticket = ignite_core::ids::TicketId::new(id.clone())
            .map_err(|e| Error::Invalid(e.to_string()))?;
        let Some((cloud, tree)) = self.cloud.get().zip(ctx.tree.as_ref()) else {
            return Err(Error::Invalid(
                "nightly work requires its leased checkout".into(),
            ));
        };
        cloud.nightly_tree(tree, &ticket)?;
        self.flush_audit(ctx)?;
        let request = AuditRequest::Nightly { ticket };
        let _work = self.work()?;
        let mut executed = 0.;
        let mut completed = 0;
        loop {
            let reply = ctx.hub.audit_work(&request)?;
            let Some(job) = reply.assigned else {
                return Ok(format!(
                    "Completed {completed} batches using {executed:.2} CPU seconds. The fleet has {:.2} CPU seconds of the nightly budget unspent.",
                    reply.nightly_shortfall_s
                ));
            };
            let (spent, ran) = self.run_assignment(ctx, &job)?;
            executed += spent;
            if !ran {
                return Ok(format!(
                    "Stopped after {completed} batches and {executed:.2} CPU seconds. No complete result for {}. The remaining allocation is unspent.",
                    job.family
                ));
            }
            completed += 1;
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

    pub(super) fn run_assignment(&self, ctx: &Context, job: &Assignment) -> Result<(f64, bool)> {
        let mut result = Completion {
            id: job.id,
            cpu_s: 0.,
            outcome: None,
            finds: Vec::new(),
            report: None,
            stopped: false,
        };
        let (measured, meter) = meter::measure(ctx, job, self.parallel(job));
        let ran = self.run_pinned(&measured, job, &mut result);
        result.cpu_s = meter.seconds();
        let completed = result.outcome.is_some() && result.cpu_s > 0.;
        let cpu_s = result.cpu_s;
        if ran.is_err() {
            result.outcome = None;
            result.finds.clear();
            result.report = None;
        }
        result.stopped = result.outcome.is_none() && crate::steps::stop_requested();
        let stopped = result.stopped;
        self.update(|state| {
            state.pending_audit = Some(result);
            // A landing that stopped this run to take its tree builds there for minutes, and
            // the next audit would only stop again at once.
            if stopped && job.ticket.is_none() {
                state.scheduled_wait = Some(self.clock.now().plus_seconds(NO_TREE_WAIT_S));
            }
        })?;
        self.flush_audit(ctx)?;
        ran?;
        Ok((cpu_s, completed))
    }

    fn run_pinned(&self, ctx: &Context, job: &Assignment, result: &mut Completion) -> Result<()> {
        if let Some(ticket) = &job.ticket {
            let Some((cloud, tree)) = self.cloud.get().zip(ctx.tree.as_ref()) else {
                return Err(Error::Invalid("missing cloud checkout".into()));
            };
            return cloud.on_master(tree, ticket, &job.commit, |path| {
                if let Some(matrix) = &job.matrix {
                    let report = self.rerun.matrix(ctx, tree, matrix)?;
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
                            None
                        };
                    }
                    result.report = Some(report);
                    return Ok(());
                }
                self.play_batch(ctx, job, tree, path, result)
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
            return self.update(|state| state.scheduled_wait = Some(until));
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
                    });
                }
            }
            Ok(())
        } else {
            self.play_batch(ctx, job, &tree, &path, result)
        };
        let released = self
            .host
            .release(&tree, result.outcome.is_some().then_some(&job.commit));
        ran.and(released)
    }

    // At the highest possible four-family share (55%), the busiest worker
    // can spend up to 33 CPU hours between 9 PM and 6 AM on four cores.
    fn parallel(&self, job: &Assignment) -> u32 {
        if job.ticket.is_some() && job.matrix.is_none() {
            self.settings.cores.clamp(1, 4)
        } else {
            1
        }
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

    fn play_batch(
        &self,
        ctx: &Context,
        job: &Assignment,
        tree: &TreeId,
        path: &Path,
        result: &mut Completion,
    ) -> Result<()> {
        let name = &job.family;
        let family = &self.audit_family(ctx, path, name)?;
        self.rerun.prepare_audit(ctx, tree, name, &family.needs)?;
        let key = format!("audit:{}:{name}", job.commit);
        let saved = self.state().batches.get(&key).cloned();
        let batch = if let Some(saved) = saved {
            saved
        } else {
            let batch = self.ask_next(ctx, name, family, tree, path)?;
            if batch.is_empty() {
                return Ok(());
            }
            self.update(|state| state.batches.insert(key.clone(), batch.clone()))?;
            batch
        };
        fs::create_dir_all(&self.settings.outputs)?;
        let parallel = self.parallel(job) as usize;
        let count = batch.len().min(parallel * 128);
        let command = family.run.as_deref().unwrap_or_default();
        let play = |index: usize, batch: &[super::state::NewCheck]| {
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
            spec.cores = 1;
            let run = ctx.launcher.run(&spec);
            let reports = adapters::jsonl_results(&fs::read_to_string(&file).unwrap_or_default());
            let _ = fs::remove_file(file);
            if run.hung
                || run.exit.is_none()
                || crate::supervise::ResultFile::ended_from_outside(&run.output)
            {
                return None;
            }
            let mut finds = Vec::new();
            for item in batch {
                let report = reports.iter().find(|r| r.check == item.check)?;
                match report.outcome {
                    Outcome::Fail => finds.push(ExplorationFind {
                        check: item.check.clone(),
                        machine: ctx.machine.clone(),
                        host: self.settings.hostname.clone(),
                        commit: job.commit.clone(),
                        replay: adapters::jsonl_run(command, &[&item.check]).join(" "),
                        output: super::explore::failure_text(
                            report,
                            &super::explore::tail(&run.output),
                        ),
                    }),
                    Outcome::Pass => {}
                    _ => return None,
                }
            }
            Some(finds)
        };
        let chunks = batch[..count].chunks(count.div_ceil(parallel));
        let Some(groups) = std::thread::scope(|scope| {
            let workers: Vec<_> = chunks
                .enumerate()
                .map(|(i, chunk)| scope.spawn(move || play(i, chunk)))
                .collect();
            workers
                .into_iter()
                .map(|worker| worker.join().ok().flatten())
                .collect::<Option<Vec<_>>>()
        }) else {
            return Ok(());
        };
        let finds: Vec<_> = groups.into_iter().flatten().collect();
        result.outcome = Some(if finds.is_empty() {
            Outcome::Pass
        } else {
            Outcome::Fail
        });
        result.finds = finds;
        self.update(|state| {
            if count == batch.len() {
                state.batches.remove(&key);
            } else {
                state.batches.insert(key, batch[count..].to_vec());
            }
            state
                .played
                .entry(name.clone())
                .or_default()
                .extend(batch[..count].iter().map(super::state::NewCheck::identity));
        })
    }
}
