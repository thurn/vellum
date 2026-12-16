//! The updater thread's loop: polls on its interval or when asked, fetches optional groups,
//! and prepares and installs a newer host, until the updater stops.

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use super::groups::Groups;
use super::host::HostWork;
use super::{GroupOptions, Outcome, POLL_INTERVAL, Poller, Shared};

/// How the thread waits: on the system's clock in a build, not at all in tests.
pub(crate) trait Clock: Send + Sync {
    /// Waits `duration`, or less when the updater stops or is asked to check.
    fn wait(&self, shared: &Shared, duration: Duration);
}

/// The system's clock.
pub(super) struct SystemClock;

impl Clock for SystemClock {
    fn wait(&self, shared: &Shared, duration: Duration) {
        let flags = shared.flags();
        let _ = shared.wake.wait_timeout_while(flags, duration, |flags| {
            !flags.stop
                && !flags.download_failed
                && !flags.check
                && flags.groups.is_none()
                && !flags.install_host
        });
    }
}

/// Runs the updater's loop on its thread until [`super::Updater`] is dropped.
pub(super) fn run(
    poller: &mut Poller,
    clock: &dyn Clock,
    groups: Option<GroupOptions>,
    mut host: Option<HostWork>,
) {
    if let Some(host) = &host {
        host.remove_leftovers(poller);
    }
    let wake = groups.as_ref().and_then(|options| options.wake.clone());
    let mut groups = groups.map(Groups::new);
    let mut next_poll = Instant::now();
    let mut next_groups = next_poll;
    let mut first = true;
    while !poller.shared.stopped() {
        let (check, wanted, install) = {
            let mut flags = poller.shared.flags();
            (
                std::mem::take(&mut flags.check),
                flags.groups.take(),
                std::mem::take(&mut flags.install_host),
            )
        };
        if install && let Some(host) = &mut host {
            host.install(poller);
        }
        if let Some(groups) = &mut groups {
            let changed = wanted.is_some();
            if let Some(wanted) = wanted {
                groups.set_wanted(poller, wanted);
            }
            // The current install's locale can change even while base files for the
            // next version are unavailable.
            if first || changed {
                next_groups = Instant::now() + groups.fetch(poller);
            }
        }
        first = false;
        if check || Instant::now() >= next_poll {
            let started = Instant::now();
            let outcome = poller.poll();
            poller.shared.set_fetching(false);
            if outcome != Outcome::Stopped {
                poller.shared.polls.fetch_add(1, Ordering::Release);
            }
            if let Outcome::Refused(_) | Outcome::Mismatch(_) = outcome {
                eprintln!("updater: {outcome}");
            }
            super::report::poll(poller.config.report, &outcome, started.elapsed());
            if outcome == Outcome::Stopped {
                next_poll = Instant::now();
                continue;
            }
            next_poll = Instant::now() + POLL_INTERVAL;
            if let Some(host) = &mut host {
                host.prepare(poller);
            }
            if matches!(outcome, Outcome::Built(_) | Outcome::Present(_)) {
                next_groups = Instant::now();
                if poller.shared.running_revoked.load(Ordering::Relaxed)
                    && let Some(wake) = &wake
                {
                    wake();
                }
            }
        }
        if let Some(groups) = &mut groups
            && Instant::now() >= next_groups
        {
            next_groups = Instant::now() + groups.fetch(poller);
        }
        let deadline = if groups.is_some() {
            next_poll.min(next_groups)
        } else {
            next_poll
        };
        clock.wait(
            &poller.shared,
            deadline.saturating_duration_since(Instant::now()),
        );
    }
}
