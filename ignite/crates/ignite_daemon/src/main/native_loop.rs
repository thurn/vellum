//! Scheduled platform checks use spare landing trees on a fixed master.
//! A failed claim or an interrupted worker leaves the hub's assignment due.
use super::{Arc, Checks, Context, Duration, Error, Parts, Result, Server, ServerJobs, thread};
use crate::idle::{IdleHost, LiveHost};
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
                    crate::manifests::refresh_tip_policy(&mut ctx);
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
        .ok_or_else(|| Error::Invalid("missing native target".into()))?;
    let result = match host.lease(&target) {
        Ok(Some((tree, _))) => {
            let result = checks.run_native(ctx, &tree, &job.schedule.family, reply.reserve);
            host.release(&tree, Some(&target))?;
            result
        }
        Ok(None) => Err(Error::Invalid("no spare tree for platform checks".into())),
        Err(error) => Err(error),
    };
    let missing_manifest = matches!(result, Err(Error::NotFound(_)));
    let (passed, total, failed, incomplete) =
        result.unwrap_or_else(|error| (0, 0, None, Some(error.to_string())));
    if !crate::manifests::candidate_policy_changed(ctx) {
        ctx.hub.native_sweep(&Request::Report {
            family: job.schedule.family,
            platform: job.schedule.platform,
            target,
            attempt: job.attempt,
            passed,
            total,
            failed,
            incomplete,
            missing_manifest,
        })?;
    }
    Ok(())
}
