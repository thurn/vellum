//! Scheduled platform checks run on a pinned master. An overdue sweep runs as an
//! internal verb so a landing or tip round can stop it and reclaim the last tree.
//! A sweep past its repair deadline holds a spare tree that nothing stops, or else the last
//! tree ahead of idle work, and a one-check sweep that late keeps it past its turn.
//! A sweep that is not overdue runs as idle work, in the same internal verb, and stops as soon
//! as an overdue one is due. While a release train verifies on the machine, only overdue sweeps
//! start, and the tip loop stops a sweep that runs as idle work.
use super::{Arc, Checks, Context, Duration, Error, MachineTrees, Parts, Result, Server, thread};
use crate::idle::{AUDIT_HOLDER, LANDING_HOLDER, OVERDUE_HOLDER, REPAIR_HOLDER, ServerJobs};
use crate::land::env::LandTrees;
use crate::server::{Verb, error_reply};
use crate::tip::TipRoundVerb;
use ignite_core::ids::Commit;
use ignite_core::protocol::Class;
use ignite_core::protocol::client::{Exit, Reply, Request};
use ignite_core::time::Timestamp;
use ignite_core::tipround::native::{self, Coverage};
use std::sync::Mutex;

impl Parts {
    pub(super) fn spawn_native(&self, server: Arc<Server>) {
        let mut ctx = self.ctx.clone();
        let trees = Arc::new(MachineTrees {
            trees: self.trees.clone(),
        });
        let sweep = Arc::new(NativeSweep::new(self.checks.clone(), trees));
        let dispatch = self.headless_dispatch.clone();
        let jobs = ServerJobs {
            server,
            repo: ctx.repo.clone(),
        };
        let hostname = self.hostname.clone();
        self.start_loop("ignite-native", Duration::from_hours(6), move |ticker| {
            loop {
                thread::sleep(Duration::from_secs(native::POLL_S));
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
    checks: Arc<Checks>,
    trees: Arc<dyn LandTrees>,
    /// The next family's assignment, claimed when the running sweep used up its turn and was
    /// asked to stop. It starts once that sweep has ended, so one reserved core stays enough.
    next: Mutex<Option<native::Reply>>,
}

impl NativeSweep {
    pub(crate) const NAME: &'static str = "native-sweep";

    /// The verb's second argument when its sweep runs as idle work. A sweep on the tip reserve
    /// has only its assignment.
    const IDLE: &'static str = "idle";

    pub(crate) fn new(checks: Arc<Checks>, trees: Arc<dyn LandTrees>) -> Self {
        Self {
            checks,
            trees,
            next: Mutex::default(),
        }
    }

    fn claim(self: &Arc<Self>, ctx: &Context, server: &Server) -> Result<()> {
        // A sweep can outlive a daemon restart. Claiming its family again would replace the
        // attempt whose commands are still running, and starting another sweep beside it
        // would spend a second reserved core. After its turn, it yields to another due family.
        if let Some((handle, request)) = server.running_internal(Self::NAME) {
            let running = request.and_then(|r| Self::assignment(&r));
            if self.queued().is_some() {
                return Ok(());
            }
            let step = server
                .steps()
                .by_handle(&handle)
                .and_then(|activity| activity.timing().1)
                .map(|(_, began)| began);
            let Some(claim) = running
                .and_then(|(job, reserve)| Self::yielding(ctx, &job, step, reserve).transpose())
            else {
                return Ok(());
            };
            let reply = ctx.hub.native_sweep(&claim?)?;
            // Without a stop, the claimed lease lapses and the family is offered again later.
            if reply.job.is_some() && server.stop_internal(&handle) {
                *self.queued() = Some(reply);
            }
            return Ok(());
        }
        let queued = self.queued().take();
        let reply = if let Some(reply) = queued {
            reply
        } else {
            let master = ctx.git.tip(&ctx.config.repository.master)?;
            ctx.hub
                .native_sweep(&Self::first(master, TipRoundVerb::verifies_train(server)))?
        };
        let Some(job) = reply.job else { return Ok(()) };
        // Idle work also runs in the verb. Run by this loop itself, it could not be stopped,
        // and no overdue sweep started until it ended: on cygnus in December 2026 one that
        // waited for cores kept four day-overdue sweeps from starting for 53 minutes.
        let request = Self::request(ctx, &job, reply.reserve);
        server.start_internal(self.clone(), request);
        Ok(())
    }

    /// The claim made while no sweep runs. Beside a release train's round only an overdue sweep
    /// starts, on the core that the round leaves it (`Reserve::Sweep`).
    pub(crate) fn first(master: Commit, train: bool) -> native::Request {
        if train {
            native::Request::ClaimOverdue {
                master,
                // No sweep runs that would have to yield, and no family has an empty name.
                yielding: String::new(),
            }
        } else {
            native::Request::Claim {
                master,
                yielding: None,
            }
        }
    }

    pub(crate) fn request(ctx: &Context, job: &Coverage, reserve: bool) -> Request {
        let mut args = vec![serde_json::to_string(job).expect("native assignment serializes")];
        if !reserve {
            args.push(Self::IDLE.into());
        }
        Request {
            verb: Self::NAME.into(),
            args,
            cwd: ctx.repo.clone(),
            session: None,
            wait_s: 0,
            pid: None,
        }
    }

    /// The sweep that `request` runs, and whether it runs from the tip reserve.
    pub(crate) fn assignment(request: &Request) -> Option<(Coverage, bool)> {
        let (job, reserve) = match request.args.as_slice() {
            [job] => (job, true),
            [job, idle] if idle == Self::IDLE => (job, false),
            _ => return None,
        };
        Some((serde_json::from_str(job).ok()?, reserve))
    }

    fn queued(&self) -> std::sync::MutexGuard<'_, Option<native::Reply>> {
        self.next
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// The claim that asks for another due family once `running` has had its turn. A sweep
    /// still inside its turn, or one started before turns were recorded, keeps running. So
    /// does a one-check sweep past its repair deadline: a stop loses the check that was
    /// running, and on jarvis a one-check corpus run longer than a turn was stopped every
    /// time. A larger or not yet listed sweep still yields, since a stopped matrix resumes
    /// from the checks that passed on its pin: on cygnus, day-overdue `client-corpus` and
    /// `client-interface-nightly` sweeps that ran to their end for hours kept every other
    /// family there, such as `client-windows-build`, from a turn for over a day.
    /// A sweep whose last attempt made no progress has a longer turn
    /// ([`native::STALLED_TURN_S`]), so a command longer than an ordinary turn can finish.
    /// `step` is when the sweep's current build or command began: one that was under way when
    /// the turn ended finishes first (see [`Coverage::yields`]).
    /// A sweep that runs as idle work (`reserve` is false) may wait for cores for as long as
    /// the machine is busy, so even inside its turn it makes way for an overdue family.
    pub(crate) fn yielding(
        ctx: &Context,
        running: &Coverage,
        step: Option<Timestamp>,
        reserve: bool,
    ) -> Result<Option<native::Request>> {
        let now = ctx.clock.now();
        let keeps = !running.yields(now, step) || (running.repair(now) && running.total == 1);
        if keeps && reserve {
            return Ok(None);
        }
        let master = ctx.git.tip(&ctx.config.repository.master)?;
        let family = running.schedule.family.clone();
        Ok(Some(if keeps {
            native::Request::ClaimOverdue {
                master,
                yielding: family,
            }
        } else {
            native::Request::Claim {
                master,
                yielding: Some(family),
            }
        }))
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
        let tracked = crate::steps::current().and_then(|a| a.handle()).is_some();
        // A sweep on cygnus was ended after 20 minutes without progress, and it had recorded no
        // step that said what it waited for.
        let leasing = crate::steps::during(format!(
            "leasing a landing tree for {}",
            job.schedule.family
        ));
        let lease = if reserve && tracked {
            // A sweep past its repair deadline first takes a spare tree that no landing
            // may stop, stopping an idle audit for it if need be. Without one it takes the
            // last free tree, which a landing can take back, again stopping an idle audit
            // for it: a sweep that waited for a spare tree behind a tip round, a landing
            // and an idle job never ran. A sweep not yet that late takes the last free tree
            // only when no idle job holds it.
            if job.repair(ctx.clock.now()) {
                match self.trees.lease_landing_keeping(REPAIR_HOLDER, target, 1) {
                    Ok(None) => self.trees.lease_landing(OVERDUE_HOLDER, target),
                    leased => leased,
                }
            } else {
                self.trees.lease_landing(AUDIT_HOLDER, target)
            }
        } else {
            self.trees.lease_landing_keeping(LANDING_HOLDER, target, 1)
        };
        drop(leasing);
        match lease {
            Ok(Some(tree)) => {
                let result = self.checks.native_report(ctx, &tree.tree, job, reserve);
                self.trees.release_landing(&tree.tree, Some(target))?;
                result
            }
            // No listing means no measurement. The hub keeps the pin's
            // earlier counts and their timestamp without renewing evidence.
            // A sweep that found no spare tree was kept from running, as a stopped one is: the
            // hub counts the native time it got instead of blaming the sweep.
            fault => Ok(native::Request::Report {
                stopped: fault.is_ok(),
                blocked: fault.is_ok().then_some(native::Blocker::NoTree),
                family: job.schedule.family.clone(),
                platform: job.schedule.platform,
                target: target.clone(),
                attempt: job.attempt,
                passed: 0,
                found: 0,
                total: 0,
                failed: None,
                incomplete: Some(fault.err().map_or_else(
                    || "no spare tree for platform checks".into(),
                    |error| error.to_string(),
                )),
                failures: Vec::new(),
                missing_manifest: false,
                repaired: false,
            }),
        }
    }
}

impl Verb for NativeSweep {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn run(&self, ctx: &Context, request: &Request) -> Reply {
        let Some((job, reserve)) = Self::assignment(request) else {
            return Reply::text(Exit::Usage, "expected a native assignment");
        };
        crate::steps::set_class(Class::Idle);
        let mut ctx = ctx.clone();
        crate::manifests::refresh_schedule_policy(&mut ctx);
        match self.execute(&ctx, &job, reserve) {
            Ok(()) => Reply::text(Exit::Success, format!("reported {}", job.schedule.family)),
            Err(error) => error_reply(&error),
        }
    }
}
