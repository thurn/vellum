//! Idle work normally waits for a quiet machine. A funded audit can request one
//! preemptible core even when ordinary work is using the rest of the pool.

use super::{Arc, IDLE_EVERY, IDLE_STALLS_AFTER, Parts, Result, Server, thread};
use crate::idle::ServerJobs;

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
                        && trees.build_disk_has_room()
                        && idle
                            .drive_scheduled(&current, &jobs, status.cores)
                            .map_err(|error| error.to_string())?
                    {
                        return Ok(());
                    }
                    if status.granted > 0
                        || status.outside * 2 >= status.cores
                        || !trees.build_disk_has_room()
                    {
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
                                prebuild = trees.start_idle_prebuild(&tip)?;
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
