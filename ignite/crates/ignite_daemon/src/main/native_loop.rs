//! Scheduled platform checks run on a pinned master. An overdue sweep runs as an
//! internal verb so a landing or tip round can stop it and reclaim the last tree.
use super::{Arc, Checks, Context, Duration, Error, MachineTrees, Parts, Result, Server, thread};
use crate::idle::{AUDIT_HOLDER, LANDING_HOLDER, ServerJobs};
use crate::land::env::LandTrees;
use crate::server::{Verb, error_reply};
use ignite_core::protocol::Class;
use ignite_core::protocol::client::{Exit, Reply, Request};
use ignite_core::tipround::native::{self, Coverage};

impl Parts {
    pub(super) fn spawn_native(&self, server: Arc<Server>) {
        let mut ctx = self.ctx.clone();
        let sweep = Arc::new(NativeSweep {
            checks: self.checks.clone(),
            trees: Arc::new(MachineTrees {
                trees: self.trees.clone(),
            }),
        });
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
                    sweep
                        .claim(&ctx, &jobs.server)
                        .map_err(|error| error.to_string())
                });
            }
        });
    }
}

pub(crate) struct NativeSweep {
    pub checks: Arc<Checks>,
    pub trees: Arc<dyn LandTrees>,
}

impl NativeSweep {
    pub(crate) const NAME: &'static str = "native-sweep";

    fn claim(self: &Arc<Self>, ctx: &Context, server: &Server) -> Result<()> {
        // A sweep can outlive a daemon restart. Claiming again could replace the
        // attempt whose commands are still running or spend a second reserved core.
        if server.running_internal(Self::NAME).is_some() {
            return Ok(());
        }
        let master = ctx.git.tip(&ctx.config.repository.master)?;
        let reply = ctx.hub.native_sweep(&native::Request::Claim { master })?;
        let Some(job) = reply.job else { return Ok(()) };
        if !reply.reserve {
            return self.execute(ctx, &job, false);
        }
        let request = Request {
            verb: Self::NAME.into(),
            args: vec![serde_json::to_string(&job).expect("native assignment serializes")],
            cwd: ctx.repo.clone(),
            session: None,
            wait_s: 0,
            pid: None,
        };
        server.start_internal(self.clone(), request);
        Ok(())
    }

    fn execute(&self, ctx: &Context, job: &Coverage, reserve: bool) -> Result<()> {
        let report = self.report(ctx, job, reserve)?;
        if !crate::manifests::schedule_policy_changed(ctx) {
            ctx.hub.native_sweep(&report)?;
        }
        Ok(())
    }

    pub(crate) fn report(
        &self,
        ctx: &Context,
        job: &Coverage,
        reserve: bool,
    ) -> Result<native::Request> {
        let target = job
            .target
            .as_ref()
            .ok_or_else(|| Error::Invalid("missing native target".into()))?;
        // Both the remote host and the daemon fallback attach the verb's handle.
        // An untracked sweep must always leave a tree free.
        let lease = if reserve && crate::steps::current().and_then(|a| a.handle()).is_some() {
            self.trees.lease_landing(AUDIT_HOLDER, target)
        } else {
            self.trees.lease_landing_keeping(LANDING_HOLDER, target, 1)
        };
        match lease {
            Ok(Some(tree)) => {
                let result = self.checks.native_report(ctx, &tree.tree, job, reserve);
                self.trees.release_landing(&tree.tree, Some(target))?;
                result
            }
            fault => Ok(native::Request::Report {
                family: job.schedule.family.clone(),
                platform: job.schedule.platform,
                target: target.clone(),
                attempt: job.attempt,
                passed: 0,
                total: 0,
                failed: None,
                incomplete: Some(fault.err().map_or_else(
                    || "no spare tree for platform checks".into(),
                    |error| error.to_string(),
                )),
                missing_manifest: false,
            }),
        }
    }
}

impl Verb for NativeSweep {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn run(&self, ctx: &Context, request: &Request) -> Reply {
        let [assignment] = request.args.as_slice() else {
            return Reply::text(Exit::Usage, "expected a native assignment");
        };
        let Ok(job) = serde_json::from_str::<Coverage>(assignment) else {
            return Reply::text(Exit::Usage, "invalid native assignment");
        };
        crate::steps::set_class(Class::Idle);
        let mut ctx = ctx.clone();
        crate::manifests::refresh_schedule_policy(&mut ctx);
        match self.execute(&ctx, &job, true) {
            Ok(()) => Reply::text(Exit::Success, format!("reported {}", job.schedule.family)),
            Err(error) => error_reply(&error),
        }
    }
}
