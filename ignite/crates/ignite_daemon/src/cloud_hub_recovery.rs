//! Recovery for the read a cloud landing needs before reusing its saved gate.
//!
//! A landing cannot start until it knows which regression checks its ticket holds. The read
//! changes nothing, so it is sent again after a lost answer or a proxy's error. It used to stop
//! 15 seconds after its first failure, as long as a hub takes to restart. At 5:37 PM Pacific on
//! December 29, 2026 the hub was slow for minutes, and each request failed after 14.6 seconds. The
//! second try used up what was left of the 15 seconds, so two landings were refused after 30
//! seconds. The hub answered one of them again two minutes after that read had begun.

use std::time::{Duration, Instant};

use ignite_core::protocol::hub::{OpenRegression, OpenRegressions};
use ignite_core::traits::Result;

use super::{CloudHub, SHORT_TIMEOUT, Sent};
use crate::hubclient::{MAX_RETRY_PAUSE, retry::restarting_status};

/// The longest the read may take with all its tries. A cloud container is frozen 4.5 minutes
/// after a turn ends, so a read that lasts longer could be cut off without any reply.
pub(super) const READ_LIMIT: Duration = Duration::from_mins(4);

/// Bounds the reads as well, so that a proxy that fails at once is not flooded.
const READ_TRIES: u32 = 15;

/// The pause before the next try after `attempt` failed tries that took `elapsed` in all, with
/// `step` more for each try. `None` when the read gives up.
fn pause_before_retry(
    attempt: u32,
    elapsed: Duration,
    limit: Duration,
    step: Duration,
) -> Option<Duration> {
    let pause = (step * attempt).min(MAX_RETRY_PAUSE);
    (attempt < READ_TRIES && elapsed + pause < limit).then_some(pause)
}

impl CloudHub {
    pub(super) fn read_gate_regressions(&self) -> Result<Vec<OpenRegression>> {
        const PATH: &str = "/regressions/open";
        let started = Instant::now();
        let mut attempt = 1;
        loop {
            let left = self.read_limit.saturating_sub(started.elapsed());
            let sent = self.send_with_timeout(
                &self.agent,
                &self.session.tokens.work_token,
                "GET",
                PATH,
                None,
                Some(left.min(SHORT_TIMEOUT)),
            );
            let elapsed = started.elapsed();
            let transient = match &sent {
                Sent::Answered { status, .. } => restarting_status(*status),
                Sent::Lost(_) => true,
            };
            let pause = (transient && !crate::steps::stop_requested())
                .then(|| pause_before_retry(attempt, elapsed, self.read_limit, self.retry_pause))
                .flatten();
            let Some(pause) = pause else {
                let endpoint = format!(
                    "/cloud/v1{PATH} after {:.2} s and {attempt} tries",
                    elapsed.as_secs_f64()
                );
                let sent = match sent {
                    Sent::Lost(error) => Sent::Lost(format!("GET {endpoint}: {error}")),
                    answered @ Sent::Answered { .. } => answered,
                };
                return sent
                    .decode::<OpenRegressions>("GET", &endpoint)
                    .map(|reply| reply.regressions);
            };
            let _waiting =
                crate::steps::waiting("the hub retry for GET /cloud/v1/regressions/open");
            std::thread::sleep(pause);
            attempt += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How long a read lasts, and its tries, when each try fails after `takes`.
    fn gives_up_after(takes: Duration) -> (Duration, u32) {
        let (mut elapsed, mut attempt) = (Duration::ZERO, 1);
        loop {
            elapsed += takes.min(READ_LIMIT.saturating_sub(elapsed));
            let step = Duration::from_millis(500);
            let Some(pause) = pause_before_retry(attempt, elapsed, READ_LIMIT, step) else {
                return (elapsed, attempt);
            };
            elapsed += pause;
            attempt += 1;
        }
    }

    /// The hub answered 113 seconds after one of the two refused reads began.
    #[test]
    fn failures_as_slow_as_those_of_december_29_leave_time_for_the_hub_to_answer() {
        let (lasted, tries) = gives_up_after(Duration::from_millis(14_600));
        assert!(lasted > Duration::from_secs(113), "{lasted:?}");
        assert!(lasted <= READ_LIMIT, "{lasted:?}");
        assert!(tries > 8, "{tries}");
    }

    #[test]
    fn a_read_that_keeps_failing_stays_within_its_limit_and_tries() {
        assert!(gives_up_after(SHORT_TIMEOUT).0 <= READ_LIMIT);
        assert_eq!(gives_up_after(Duration::ZERO).1, READ_TRIES);
    }
}
