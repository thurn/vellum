//! Scheduled platform checks use spare landing trees on a fixed master.
//! A failed claim or an interrupted worker leaves the hub's assignment due.
use super::{Arc, Checks, Context, Duration, Error, Parts, Result, Server, thread};
use crate::idle::{IdleHost, LiveHost, ServerJobs};
use ignite_core::tipround::native::Request;

impl Parts {
    pub(super) fn spawn_native(&self, server: Arc<Server>) {
        let mut ctx = self.ctx.clone();
        let checks = self.checks.clone();
        let host = LiveHost {
            trees: Arc::new(self.trees.clone()),
            repo: ctx.repo.clone(),
        };
        let dispatch = self.headless_dispatch.clone();
        let jobs = ServerJobs {
            server,
            repo: ctx.repo.clone(),
        };
        let hostname = self.hostname.clone();
        self.start_loop("ignite-native", Duration::from_hours(6), move |ticker| {
            loop {
                thread::sleep(Duration::from_secs(60));
                ticker.round(|| {
                    crate::manifests::refresh_schedule_policy(&mut ctx);
                    if !ctx.config.gate.zero_extra_builds
                        || ctx.config.effective_candidate().is_none()
                        || !ctx
                            .config
                            .candidate_hosts()
                            .values()
                            .any(|h| h.eq_ignore_ascii_case(&hostname))
                        || jobs.paused(dispatch.pool())
                    {
                        return Ok(());
                    }
                    sweep(&ctx, &checks, &host).map_err(|error| error.to_string())
                });
            }
        });
    }
}

fn sweep(ctx: &Context, checks: &Checks, host: &dyn IdleHost) -> Result<()> {
    let master = ctx.git.tip(&ctx.config.repository.master)?;
    let reply = ctx.hub.native_sweep(&Request::Claim { master })?;
    let Some(job) = reply.job else { return Ok(()) };
    let target = job
        .target
        .clone()
        .ok_or_else(|| Error::Invalid("missing native target".into()))?;
    let report = match host.lease(&target) {
        Ok(Some((tree, _))) => {
            let result = checks.native_report(ctx, &tree, &job, reply.reserve);
            host.release(&tree, Some(&target))?;
            result?
        }
        fault => Request::Report {
            family: job.schedule.family,
            platform: job.schedule.platform,
            target,
            attempt: job.attempt,
            passed: 0,
            total: 0,
            failed: None,
            incomplete: Some(fault.err().map_or_else(
                || "no spare tree for platform checks".into(),
                |error| error.to_string(),
            )),
            missing_manifest: false,
        },
    };
    if !crate::manifests::schedule_policy_changed(ctx) {
        ctx.hub.native_sweep(&report)?;
    }
    Ok(())
}
