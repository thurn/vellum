//! Running a landing again under the daemon's new build when it was started under an older one.
//!
//! A verb process runs the executable that started it, so a landing whose verb process outlives a
//! restart of the daemon into a new release goes on with the old release's code. When that code
//! is what the release fixed, the landing keeps the bug: on 2026-11-18 six landings went on
//! waiting for the express lane under a broken daemon for minutes after the fix had reached every
//! machine, until each session stopped its landing and landed again by hand.
//!
//! So a restarted daemon that finds a `land` verb process alive whose row names another Ignite
//! commit than its own, and whose release changed the landing code between the two (the `land`
//! module, see [`crate::update::scope::affects_landing`]), asks that landing to stop, exactly as
//! `ignite stop` would. A release that changed only other daemon code leaves the landing running
//! under its build, as a `check` or `test` is, so the daemon need not wait for the landings that
//! run before it restarts. On 2026-11-19 every restart instead waited up to its 600 s cap
//! while landings ran, because each landing would have been run again, and `ignite wait
//! deploy-<commit>` took 470 to 563 s during bursts of landings. A landing whose
//! push has begun refuses to stop (the refusal is kept in the local database, so the restarted
//! daemon knows it), and is left to finish under the old build: a push cut short may or may not
//! have reached the remote. Asking for the stop first also means a landing about to begin its push
//! no longer can, because its refusal is then turned down.
//!
//! A landing whose gate runs is not stopped until the gate ends: the verb process reports the
//! gate with each step (see `crate::steps::gate`), and a thread waits for the report to say it
//! has ended. Stopping mid-gate ended the gate's builds and tests, which the run again started
//! over; stopped after the gate, the run again finds each of its checks in the result cache. A
//! verb process of a build that does not report its gate is stopped at once, as before.
//!
//! A landing that agreed to stop and is still running [`Processes::stop_wait`] later (the
//! [`STOP_WAIT`] of `ignite stop`) never looks at its stop where it is, and its verb process is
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
//! Only landings are stopped for an older build. A `check` or `test` started under the old build
//! only reports on a commit, its commands would be ended and started again, and the landing gate
//! runs the checks again under the new build anyway; so it finishes under the build that started
//! it.
//!
//! A `tip-round` also finishes under the build that started it, whatever the release changed.
//! Until 2026-12-10 a restart into a release that changed the `tip` module stopped the round,
//! and the tip loop started a new one. Ignite's own code changed the `tip` module several times
//! an hour, so on jarvis from 2026-12-09 17:00 to 2026-12-10 08:30, restarts stopped seven of 31
//! rounds. Three of the replacement rounds ran at the same commit,
//! where the stopped round had been cut off while listing families, so the replacement built the
//! same products again: 28 builds and 1.77 core-hours. A hung round needs no stop here: the
//! daemon ends any `tip-round` that makes no progress for its stall limit, under any build (see
//! `server/stalled.rs`). A fix to a round's logic that does not hang it takes effect at the next
//! round.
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
use crate::update::scope::{Source, landing_changes};

/// The verbs whose verb process a restarted daemon stops and runs again under its own build.
pub const RESTARTED_UNDER_NEW_BUILD: &[&str] = &["land"];

/// The version an executable outside the executable store reports, which says nothing about
/// what code it runs.
const UNKNOWN_VERSION: &str = "unknown";

/// How many of the server's watch intervals a restarted daemon waits for an outdated landing's
/// first step report, which says whether its gate runs, before it stops the landing anyway.
const FIRST_REPORT_WATCHES: u32 = 5;

impl Server {
    /// For a verb process the restarted daemon found alive: when it runs a landing under another
    /// build than the daemon's own and agrees to stop, asks it to stop and returns true; once the
    /// process has ended, a new verb process runs the landing again under the same handle. A
    /// landing whose gate runs is asked once the gate ends, and true is returned at once. False
    /// otherwise, as for any other verb or when the landing's push has begun.
    pub(super) fn restart_if_outdated(
        &self,
        handle: &Handle,
        verb: &str,
        request: Option<&Request>,
    ) -> bool {
        if !RESTARTED_UNDER_NEW_BUILD.contains(&verb) {
            return false;
        }
        let Some(processes) = &self.processes else {
            return false;
        };
        let Some(own) = processes
            .version
            .as_deref()
            .filter(|v| *v != UNKNOWN_VERSION)
        else {
            return false;
        };
        let shared = self.shared();
        let Some(old) = shared
            .row(handle)
            .and_then(|row| row.executable)
            .filter(|old| old != own && old != UNKNOWN_VERSION)
        else {
            return false;
        };
        if !landing_code_changed(processes.git.as_deref(), &old, own) {
            eprintln!(
                "ignite: `ignite {verb}` ({handle}) goes on under ignite {}: ignite {} changed \
                 none of the landing code",
                short(&old),
                short(own)
            );
            return false;
        }
        let (Some(request), Some(rerun)) = (request.cloned(), self.registry.resumable(verb)) else {
            return false;
        };
        let Some(activity) = self.steps.by_handle(handle) else {
            return false;
        };
        let note = format!(
            "{handle} was restarted under ignite {}: it had not begun its push under ignite {}",
            short(own),
            short(&old)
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
            own: own.to_owned(),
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

/// Whether a landing started under the build `old` would run other landing code under `own`
/// (see [`crate::update::scope::affects_landing`]). True whenever that cannot be told: with no
/// `git`, when either version is not a commit, when `own` does not follow `old`, or when Git
/// fails, since running the landing again is what keeps a fix from missing it.
fn landing_code_changed(git: Option<&dyn Git>, old: &str, own: &str) -> bool {
    let (Some(git), Ok(old), Ok(own)) = (git, Commit::new(old), Commit::new(own)) else {
        return true;
    };
    if !git.is_ancestor(&old, &own).unwrap_or(false) {
        return true;
    }
    // The landing code is the `land` module, which never lies in the check manifests' directory,
    // so this needs no directory to leave out.
    landing_changes(git, Source::ignite(""), &old, &own).map_or(true, |changes| !changes.is_empty())
}

/// The first seven characters of a commit, as `ignite status` shows it.
fn short(commit: &str) -> &str {
    commit.get(..7).unwrap_or(commit)
}
