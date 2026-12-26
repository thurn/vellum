//! A nightly audit waits for a hub that has stopped answering.
//!
//! On 2026-12-25 the hub's disk was full for about 37 minutes, and it answered every write with
//! `500: sqlite: disk I/O error`. The `client-autoplay-explore` audit gave up after five tries
//! in a few seconds, its session closed the ticket, and the 37,959 CPU seconds left could not
//! run, although six hours of the night remained when the hub recovered.

use ignite_core::traits::{Error, Result};

use super::super::Idle;
use super::super::nightly_tally::NightlyTally;
use super::NIGHTLY_WALL_S;
use crate::cloud_trees::NightlyCheckout;
use ignite_core::time::Timestamp;

/// Whether the same request may succeed later. The hub's refusal of this machine is also an
/// [`Error::Unreachable`], but asking again does not change it.
fn may_recover(error: &Error) -> bool {
    matches!(error, Error::Unreachable(_)) && !crate::hubclient::refused(error)
}

impl Idle {
    /// Makes a request of the hub, again after each pause while the hub cannot be reached or
    /// fails, until the command that began at `started` has used its time or is asked to stop.
    /// Every request of a nightly audit may be repeated after a lost answer: the hub takes a
    /// result once, and a new request for a batch ends the ticket's batch that never ran.
    pub(super) fn outlast<T>(
        &self,
        started: Timestamp,
        request: impl Fn() -> Result<T>,
    ) -> Result<T> {
        let mut failed_at = None;
        loop {
            let error = match request() {
                Err(error) if may_recover(&error) => error,
                answered => {
                    if let Some(at) = failed_at {
                        let waited = self.clock.now().seconds_since(at) / 60.;
                        crate::steps::step(format!(
                            "the hub answers again after {waited:.0} minutes"
                        ));
                    }
                    return answered;
                }
            };
            if self.clock.now().seconds_since(started) >= NIGHTLY_WALL_S {
                return Err(error);
            }
            if failed_at.is_none() {
                failed_at = Some(self.clock.now());
                crate::steps::step(format!(
                    "the hub is not answering ({error}); asking again every {} seconds",
                    self.settings.hub_pause.as_secs()
                ));
            }
            let stopped = if let Some(activity) = crate::steps::current() {
                activity.wait_stop_requested(self.settings.hub_pause)
            } else {
                std::thread::sleep(self.settings.hub_pause);
                false
            };
            if stopped {
                return Err(error);
            }
        }
    }
}

/// How a nightly audit ends when [`Idle::outlast`] gave up. A hub that did not answer leaves the
/// allocation open, so the text asks for the command again and says nothing is lost.
pub(super) fn unanswered(
    checkout: &mut NightlyCheckout<'_>,
    error: Error,
    tally: &NightlyTally,
) -> Result<(bool, String)> {
    if !may_recover(&error) {
        return Err(error);
    }
    if crate::steps::stop_requested() {
        return Ok((false, format!("Stopped: {}.", tally.summary())));
    }
    checkout.keep_pin();
    Ok((
        true,
        format!(
            "Unfinished: {}. The hub is not answering ({error}). A finished batch's result is saved and is sent first by the next command. The allocation stays open until it expires, so do not close the ticket: run `ignite audit --nightly {}` again to continue.",
            tally.summary(),
            checkout.ticket()
        ),
    ))
}
