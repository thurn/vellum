//! Stopping a landing that runs under a build known to be harmful, and running it again under the
//! daemon's own build.
//!
//! A verb process runs the executable that started it, so a landing whose verb process outlives a
//! restart of the daemon into a new release finishes with the old release's code, as a `check`, a
//! `test` and a `tip-round` do. That is the rule: a daemon restart never ends or repeats a
//! landing's work, whatever the release changed.
//!
//! The one exception is asked for by name. On 2026-11-18 six landings went on waiting for the
//! express lane under a broken build for minutes after the fix had reached every machine, until
//! each session stopped its landing and landed again by hand. So `[self_update]
//! recall_landings_before` in `ignite.toml` may name the commit that fixed such a bug. A
//! restarted daemon that finds a `land` verb process alive whose build does not contain that
//! commit asks the landing to stop, exactly as `ignite stop` would. It recalls nothing when the
//! value is unset, when Git cannot resolve it or the landing's build, or when the daemon's own
//! build lacks the commit too, as after a rollback: running the landing again would then not help
//! it, and each later restart would stop it again.
//!
//! From 2026-11-18 to 2026-12-23 the daemon instead compared the `land` module of the two builds
//! and stopped every landing for which it differed. In the last 25 hours of that, 15 of 46
//! releases changed the module, and 9 landings lost 8.1 hours between them.
//!
//! A landing whose push has begun refuses to stop (the refusal is kept in the local database, so
//! the restarted daemon knows it), and is left to finish under the old build: a push cut short
//! may or may not have reached the remote. Asking for the stop first also means a landing about to
//! begin its push no longer can, because its refusal is then turned down.
//!
//! A landing whose gate runs is not stopped until the gate ends: the verb process reports the
//! gate with each step (see `crate::steps::gate`), and a thread waits for the report to say it
//! has ended. The run again then finds the finished gate's result (see `crate::land::progress`).
//! A landing that agreed to stop and still runs after [`Processes::stop_wait`] ([`STOP_WAIT`],
//! 60 s) does not look at its stop where it is, such as in a loop on the CPU: its verb process is
//! ended with its process group, as `ignite stop` ends one. On 2026-11-19 two landings spent
//! over an hour in a loop on the CPU while planning their gates, and each restart of the daemon
//! asked them to stop again without effect, until someone ended the verb process by hand.
//!
//! A landing that stops unwinds as from a failure, giving back its cores, lease and landing tree.
//! Its `stopped` reply is not handed to whoever waits on the handle ([`Handles::hold_stopped`]):
//! once the verb process has ended, the daemon makes the handle's row `running` again with the
//! same request, so the same note and session, and runs the landing again in a new verb process
//! under the same handle (see `server/resume.rs`). The session's `ignite wait` on the handle goes
//! on waiting and gets the new run's reply; a wait that ends first says, in a `restart` line, that
//! the landing was restarted under the new build.
//!
//! A hung `tip-round` needs no recall: the daemon ends any that makes no progress for its stall
//! limit, under any build (see `server/stalled.rs`).
//!
//! Its tests are in `outdated_tests.rs`, which uses the verb processes of `process_tests.rs`.
//!
//! [`Handles::hold_stopped`]: crate::handles::Handles::hold_stopped
//! [`Processes::stop_wait`]: super::process::Processes::stop_wait
//! [`STOP_WAIT`]: crate::stop::STOP_WAIT

use std::sync::Arc;
use std::time::{Duration, Instant};

use ignite_core::ids::{Commit, Handle};
use ignite_core::protocol::client::Request;
use ignite_core::traits::Git;

use super::process::Shared;
use super::{Server, Verb};
use crate::host::Host;
use crate::stop::EndVerbProcess;

/// The verb whose verb process a restarted daemon may recall.
const LAND: &str = "land";

/// How many of the server's watch intervals a restarted daemon waits for a recalled landing's
/// first step report, which says whether its gate runs, before it stops the landing anyway.
const FIRST_REPORT_WATCHES: u32 = 5;

impl Server {
    /// For a verb process the restarted daemon found alive: when it runs a landing whose build
    /// lacks the commit that `recall_landings_before` names and agrees to stop, asks it to stop
    /// and returns true; once the process has ended, a new verb process runs the landing again
    /// under the same handle. A landing whose gate runs is asked once the gate ends, and true is
    /// returned at once. False otherwise, as for any other verb or when the landing's push has
    /// begun.
    pub(super) fn recall_landing(
        &self,
        handle: &Handle,
        verb: &str,
        request: Option<&Request>,
    ) -> bool {
        let Some(fix) = &self.ctx.config.self_update.recall_landings_before else {
            return false;
        };
        if verb != LAND {
            return false;
        }
        let Some(processes) = &self.processes else {
            return false;
        };
        let (Some(git), Some(own)) = (&processes.git, &processes.version) else {
            return false;
        };
        let Some(old) = self.shared().row(handle).and_then(|row| row.executable) else {
            return false;
        };
        if !lacks_fix(git.as_ref(), fix, &old, own) {
            return false;
        }
        let (Some(request), Some(rerun)) = (request.cloned(), self.registry.resumable(verb)) else {
            return false;
        };
        let Some(activity) = self.steps.by_handle(handle) else {
            return false;
        };
        let note = format!(
            "{handle} was restarted under ignite {}: ignite {}, which it ran under, lacks the fix \
             {}",
            short(own),
            short(&old),
            short(fix)
        );
        let restart = Restart {
            shared: self.shared(),
            host: processes.host.clone(),
            ending: Ending {
                ender: processes.ender.clone(),
                wait: processes.stop_wait,
            },
            handle: handle.clone(),
            verb: verb.to_owned(),
            old,
            own: own.clone(),
            note,
            rerun,
            request,
        };
        if !activity.in_gate() && activity.view().step.is_some() {
            return restart.stop_and_run_again(&activity);
        }
        // The landing's gate runs, or the verb process has not yet told this daemon what it
        // does: the stop waits for the gate to end (see `crate::steps::gate`).
        eprintln!(
            "ignite: `ignite {verb}` ({handle}) runs under ignite {}; it is stopped to run again \
             under ignite {} once its gate ends",
            restart.old, restart.own
        );
        let name = format!("ignite-gate-end-{handle}");
        if let Err(error) = std::thread::Builder::new()
            .name(name)
            .spawn(move || restart.after_the_gate(&activity))
        {
            eprintln!("ignite: cannot wait for the gate of {handle} to end: {error}");
            return false;
        }
        true
    }
}

/// A landing to stop and run again under the daemon's own build.
struct Restart {
    shared: Shared,
    host: Arc<Host>,
    ending: Ending,
    handle: Handle,
    verb: String,
    old: String,
    own: String,
    note: String,
    rerun: Arc<dyn Verb>,
    request: Request,
}

impl Restart {
    /// Asks the landing to stop and, once its process has ended, runs it again. False when the
    /// landing refuses, because its push has begun: it is then left to finish.
    fn stop_and_run_again(self, activity: &crate::steps::Activity) -> bool {
        let Restart {
            shared,
            host,
            ending,
            handle,
            verb,
            old,
            own,
            note,
            rerun,
            request,
        } = self;
        shared.handles.hold_stopped(&handle, &note);
        if let Err(reason) = activity.request_stop() {
            shared.handles.release_hold(&handle, false);
            eprintln!(
                "ignite: `ignite {verb}` ({handle}) runs under ignite {old} and is left to \
                 finish: {reason}"
            );
            return false;
        }
        eprintln!(
            "ignite: stopping `ignite {verb}` ({handle}), which runs under ignite {old}, to run \
             it again under ignite {own}"
        );
        let (waited, held) = (handle.clone(), shared.clone());
        let spawned = std::thread::Builder::new()
            .name(format!("ignite-restart-{handle}"))
            .spawn(move || {
                run_again_once_ended(&shared, &host, &waited, &verb, &ending, rerun, request);
            });
        if let Err(error) = spawned {
            // The stop was asked, so the process ends `stopped`, and that reply must reach its
            // waiters after all.
            eprintln!("ignite: cannot wait to run {handle} again: {error}");
            held.handles.release_hold(&handle, false);
        }
        true
    }

    /// Waits until the landing's gate has ended, then stops it and runs it again. A verb process
    /// sends its step to a restarted daemon within about a second; one that has reported none
    /// after [`FIRST_REPORT_WATCHES`] watches is stopped as one whose build reports no gate is. A
    /// landing that ends first, or refuses the stop, has its own reply handed on.
    fn after_the_gate(self, activity: &crate::steps::Activity) {
        let asked = Instant::now();
        loop {
            if !crate::verbproc::alive(&self.shared.home, &self.handle) {
                self.shared.deliver_if_finished(&self.handle);
                return;
            }
            let reported = activity.view().step.is_some();
            let waited_out = asked.elapsed() >= self.shared.watch * FIRST_REPORT_WATCHES;
            if !activity.in_gate() && (reported || waited_out) {
                break;
            }
            std::thread::sleep(self.shared.watch);
            if self.shared.server.upgrade().is_none() {
                return;
            }
        }
        let (shared, handle) = (self.shared.clone(), self.handle.clone());
        if !self.stop_and_run_again(activity) {
            while crate::verbproc::alive(&shared.home, &handle) {
                std::thread::sleep(shared.watch);
                if shared.server.upgrade().is_none() {
                    return;
                }
            }
            shared.deliver_if_finished(&handle);
        }
    }
}

/// How a verb process asked to stop is ended when it does not.
struct Ending {
    ender: Option<Arc<dyn EndVerbProcess>>,
    /// How long it has to end by itself.
    wait: Duration,
}

/// Waits until `handle`'s verb process ends, ending it once it has run on for `ending.wait`
/// after the stop was asked. Returns false if the server was dropped while waiting.
fn wait_and_end_if_stuck(shared: &Shared, handle: &Handle, verb: &str, ending: &Ending) -> bool {
    let asked = Instant::now();
    let mut ender = ending.ender.as_ref();
    while crate::verbproc::alive(&shared.home, handle) {
        if asked.elapsed() >= ending.wait
            && let Some(end) = ender.take()
        {
            match end.end(handle) {
                Ok(Some(what)) => eprintln!(
                    "ignite: ended {what}: `ignite {verb}` ({handle}) had not stopped within \
                     {} s of being asked",
                    ending.wait.as_secs()
                ),
                Ok(None) => {}
                Err(reason) => eprintln!(
                    "ignite: `ignite {verb}` ({handle}) did not stop and could not be ended: \
                     {reason}"
                ),
            }
        }
        std::thread::sleep(shared.watch);
        if shared.server.upgrade().is_none() {
            return false;
        }
    }
    true
}

/// Waits until the verb process of `handle` has ended, ending it once it has run on for
/// `ending.wait` after the stop was asked, then runs `verb` again under the same handle with
/// `request` if it ended `stopped`, as asked, or died without a reply. A landing that finished
/// on its own first has its reply handed on.
fn run_again_once_ended(
    shared: &Shared,
    host: &Arc<Host>,
    handle: &Handle,
    verb: &str,
    ending: &Ending,
    rerun: Arc<dyn Verb>,
    request: Request,
) {
    if !wait_and_end_if_stuck(shared, handle, verb, ending) {
        return;
    }
    let state = shared.row(handle).map(|row| row.state);
    if !matches!(state.as_deref(), Some("stopped" | "running")) {
        shared.handles.release_hold(handle, false);
        shared.deliver_if_finished(handle);
        return;
    }
    host.end_runs_of(handle);
    host.hand_back(handle);
    shared.handles.reopen(handle, &request);
    shared.handles.release_hold(handle, true);
    super::resume::run_again(shared, handle, verb, Ok((rerun, request)), true);
}

/// Whether the build `old` lacks the commit `fix` while the daemon's build `own` contains it.
/// False whenever Git cannot tell: a build outside the executable store reports no commit, and
/// `fix` may be mistyped. [`Git::is_ancestor`] answers false for a commit it does not know, so
/// that `old` is a known commit is asked apart, by whether it is in its own history.
fn lacks_fix(git: &dyn Git, fix: &str, old: &str, own: &str) -> bool {
    let (Ok(fix), Ok(old), Ok(own)) = (Commit::new(fix), Commit::new(old), Commit::new(own)) else {
        return false;
    };
    git.is_ancestor(&fix, &own).unwrap_or(false)
        && git.is_ancestor(&old, &old).unwrap_or(false)
        && !git.is_ancestor(&fix, &old).unwrap_or(true)
}

/// The first seven characters of a commit, as `ignite status` shows it.
fn short(commit: &str) -> &str {
    commit.get(..7).unwrap_or(commit)
}
