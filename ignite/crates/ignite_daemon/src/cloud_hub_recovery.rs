//! Recovery for the read a cloud landing needs before reusing its saved gate.

use std::time::Instant;

use ignite_core::protocol::hub::{OpenRegression, OpenRegressions};
use ignite_core::traits::Result;

use super::{CloudHub, LANDING_TRIES, REQUEST_TIMEOUT, Sent};
use crate::hubclient::{MAX_RETRY_PAUSE, RESTART_WINDOW, retry::restarting_status};

/// At the usual backoff, nine attempts fit in the restart window. Bound the
/// number of reads as well so a shorter pause cannot flood the hub.
const READ_TRIES: u32 = 9;

impl CloudHub {
    pub(super) fn read_gate_regressions(&self) -> Result<Vec<OpenRegression>> {
        const PATH: &str = "/regressions/open";
        let started = Instant::now();
        let mut budget = REQUEST_TIMEOUT;
        let mut attempt = 1;
        let mut restarting = false;
        loop {
            let left = budget.saturating_sub(started.elapsed());
            let sent = self.send_with_timeout(
                &self.agent,
                &self.session.tokens.work_token,
                "GET",
                PATH,
                None,
                Some(left),
            );
            let elapsed = started.elapsed();
            let transient = match &sent {
                Sent::Answered { status, .. } => restarting_status(*status),
                Sent::Lost(_) => true,
            };
            if transient && !restarting {
                budget = budget.min(elapsed + RESTART_WINDOW);
                restarting = true;
            }
            let retry = (transient && attempt < READ_TRIES)
                || (sent.retryable() && attempt < LANDING_TRIES);
            let pause = (self.retry_pause * attempt).min(MAX_RETRY_PAUSE);
            if !retry || pause >= budget.saturating_sub(elapsed) {
                let endpoint = format!("/cloud/v1{PATH} after {:.2} s", elapsed.as_secs_f64());
                let sent = match sent {
                    Sent::Lost(error) => Sent::Lost(format!("GET {endpoint}: {error}")),
                    answered @ Sent::Answered { .. } => answered,
                };
                return sent
                    .decode::<OpenRegressions>("GET", &endpoint)
                    .map(|reply| reply.regressions);
            }
            let _waiting =
                crate::steps::waiting("the hub retry for GET /cloud/v1/regressions/open");
            std::thread::sleep(pause);
            attempt += 1;
        }
    }
}
