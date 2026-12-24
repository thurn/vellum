//! Idle work normally waits for a quiet machine. A funded audit can request one
//! preemptible core even when ordinary work is using the rest of the pool. While a release
//! train verifies on the machine, no prebuild and no other idle work starts, a funded audit
//! included, and the tip loop stops idle work that was already running.

use super::{Arc, IDLE_EVERY, IDLE_STALLS_AFTER, Parts, Result, Server, thread};
use ignite_core::ids::Commit;
use ignite_core::protocol::tickets::TicketQuery;
use ignite_core::traits::Hub;

use crate::idle::ServerJobs;
use crate::sched::Status;
use crate::tip::TipRoundVerb;
use crate::trees::Trees;

impl Parts {
    /// While Ignite holds no cores, outside work leaves at least half the machine free and
    /// nothing pauses the pool, keeps one free tree built at the tip and runs one idle job.
    pub(super) fn spawn_idle(&self, server: Arc<Server>) {
        let jobs = ServerJobs {
            server,
            repo: self.ctx.repo.clone(),
        };
        let (ctx, idle, trees, scheduler, headless_dispatch) = (
            self.ctx.clone(),
            self.idle.clone(),
            self.trees.clone(),
            self.scheduler.clone(),
            self.headless_dispatch.clone(),
        );
        self.start_loop("ignite-idle", IDLE_STALLS_AFTER, move |ticker| {
            let mut prebuild: Option<thread::JoinHandle<Result<()>>> = None;
            // The tip and products of the last idle prebuild started. A prebuild of only some
            // products records no built commit, so this keeps the loop from resetting a free
            // tree to the same tip and building the same products again every round.
            let mut last: Option<(Commit, Vec<String>)> = None;
            loop {
                thread::sleep(IDLE_EVERY);
                ticker.round(|| {
                    // A job a round started runs in a verb process (`idle-job`) and is not
                    // waited for; until it finishes, the round does no other idle work. A
                    // restarted daemon finds the job's handle and settles it the same way.
                    match idle.settle(&jobs) {
                        Ok(true) => return Ok(()),
                        Ok(false) => {}
                        Err(error) => {
                            eprintln!("ignite: idle work: {error}");
                            return Err(format!("idle work: {error}"));
                        }
                    }
                    if let Err(error) = idle.retry_recoveries(&ctx) {
                        eprintln!("ignite: idle recovery notices were not saved: {error}");
                    }
                    let pool = headless_dispatch.pool();
                    if jobs.paused(pool) {
                        return Ok(());
                    }
                    if prebuild.as_ref().is_some_and(|build| !build.is_finished()) {
                        return Ok(());
                    }
                    let status = scheduler.status();
                    let mut current = ctx.clone();
                    crate::manifests::refresh_tip_policy(&mut current);
                    if current.config.audits.enabled()
                        && !TipRoundVerb::verifies_train(&jobs.server)
                        && trees.build_disk_has_room()
                        && idle
                            .drive_scheduled(&current, &jobs, status.cores)
                            .map_err(|error| error.to_string())?
                    {
                        return Ok(());
                    }
                    if !machine_is_quiet(&jobs.server, &status) || !trees.build_disk_has_room() {
                        return Ok(());
                    }
                    let preparation = if let Some(build) = prebuild.take() {
                        match build.join() {
                            Ok(result) => result,
                            // The daemon restarts and resets any tree left in Prebuilding.
                            Err(panic) => std::panic::resume_unwind(panic),
                        }
                    } else {
                        crate::steps::step("choosing a free tree to prebuild");
                        ctx.git
                            .tip(&ctx.config.repository.staging)
                            .map_or(Ok(()), |tip| {
                                let products = ready_products(ctx.hub.as_ref(), &trees);
                                let chosen = (tip, products);
                                if last.as_ref() != Some(&chosen) {
                                    prebuild = trees.start_idle_prebuild(&chosen.0, &chosen.1)?;
                                    if prebuild.is_some() {
                                        last = Some(chosen);
                                    }
                                }
                                Ok(())
                            })
                    };
                    if prebuild.is_some() {
                        return Ok(());
                    }
                    let mut failure = preparation.err().map(|error| {
                        eprintln!("ignite: no tree kept built: {error}");
                        format!("no tree kept built: {error}")
                    });
                    crate::steps::step("choosing idle work");
                    if let Err(error) = idle.drive(&ctx, &jobs, pool) {
                        eprintln!("ignite: idle work: {error}");
                        failure = Some(format!("idle work: {error}"));
                    }
                    failure.map_or(Ok(()), Err)
                });
            }
        });
    }
}

/// Whether a prebuild or an unfunded idle job may start: no command holds cores, outside work
/// leaves at least half the machine free, and no release train is verifying here. A train's
/// round holds no cores for moments between its commands, and a prebuild started in one of them
/// compiles for up to half an hour beside the rest of the round.
pub(crate) fn machine_is_quiet(server: &Server, status: &Status) -> bool {
    status.granted == 0
        && status.outside * 2 < status.cores
        && !TipRoundVerb::verifies_train(server)
}

/// The products a free tree's idle prebuild builds: what a lease would prebuild for any ticket
/// that is ready now ([`crate::trees::TreeConfig::idle_prebuild_products`]). Nothing when no
/// ticket is ready or the hub does not answer.
fn ready_products(hub: &dyn Hub, trees: &Trees) -> Vec<String> {
    let query = TicketQuery {
        ready: true,
        limit: Some(READY_LIMIT),
        ..TicketQuery::default()
    };
    let tickets = match hub.tickets(&query) {
        Ok(tickets) => tickets,
        Err(error) => {
            eprintln!("ignite: no idle prebuild, the ready tickets are unknown: {error}");
            return Vec::new();
        }
    };
    let ready: Vec<_> = tickets
        .iter()
        .map(|ticket| {
            let families = ignite_hub::routes::dispatch::explicit_check_families(ticket);
            (
                crate::claim::brief::named_files(ticket),
                families.into_iter().collect(),
            )
        })
        .collect();
    trees.config().idle_prebuild_products(&ready)
}

/// How many ready tickets choose the idle prebuild. The ready list is usually a handful of
/// tickets, because the worker pool claims them within minutes.
const READY_LIMIT: u32 = 50;
