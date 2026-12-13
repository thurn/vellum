//! A candidate whose missing results cost more than one CPU allowance is verified again at
//! the same commit instead of being handed on to the newest staging commit.

use serde::{Deserialize, Serialize};

use ignite_core::ids::Commit;
use ignite_core::tipround::shared::{Obstacle, Status, failed};

use super::State;

/// A pin to verify again at the same commit with a fresh allowance.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct BudgetRetry {
    pub(super) commit: Commit,
    pub(super) missing: u64,
    /// Whether the next cut takes this commit again instead of the newest staging commit.
    pub(super) due: bool,
}

/// The commit to cut again in place of the newest staging commit, when the last pin ran out of
/// budget and no urgent event asks for a newer one. See [`State::settle`].
pub(super) fn cut(
    retry: Option<&BudgetRetry>,
    status: &Status,
    master: &Commit,
    history: &[Commit],
) -> Option<Commit> {
    let retry = retry.filter(|r| r.due)?;
    (status.urgent.is_none()
        && status.pinned.is_none()
        && retry.commit != *master
        && history.contains(&retry.commit))
    .then(|| retry.commit.clone())
}

impl State {
    /// Counts what one verifier's terminal report left without a verdict, and notes whether
    /// any check failed. `omitted` checks without a verdict were left out of `obstacles`.
    pub(super) fn note_obstacles(&mut self, obstacles: &[Obstacle], omitted: u32) {
        let failures = obstacles
            .iter()
            .filter(|o| failed(&o.cause) || o.broken_green)
            .count();
        self.pin_failed |= failures > 0;
        self.pin_missing = self
            .pin_missing
            .saturating_add((obstacles.len() - failures) as u64)
            .saturating_add(u64::from(omitted));
    }

    /// Clears what the last pin's verifiers reported and any retry it asked for, when the
    /// hub cuts a new pin.
    pub(super) fn start_pin(&mut self) {
        self.retry_blocked = false;
        self.urgent_after_pin = false;
        self.pin_failed = false;
        self.pin_missing = 0;
        if let Some(retry) = &mut self.budget_retry {
            retry.due = false;
        }
    }

    /// Releases the pin once every canonical verifier has finished or waits on a peer.
    ///
    /// A candidate whose missing results cost more than one CPU allowance can be verified
    /// only across several rounds. Cutting the newest staging commit after each one threw that
    /// work away: on 2026-12-13 a landing that touched the client changed the inputs of about
    /// 235,000 checks, jarvis verified some 100,000 of them per candidate, and every next
    /// candidate missed the cache for nearly all of them again, so `master` stayed put for
    /// more than ten hours. So a pin that stopped only because the allowance ran out, with no failed
    /// check and no broken build, is cut again at the same commit with a fresh allowance, and
    /// the cache keyed by input digest keeps what the last round verified. It is cut again
    /// only while each round leaves fewer checks without a verdict than the one before, so a
    /// round that makes no progress hands the candidate on to the newest staging commit.
    pub(super) fn settle(&mut self) {
        let status = &mut self.status;
        if status.completed.is_empty() {
            return;
        }
        if status
            .policy
            .candidate
            .canonical_hosts
            .keys()
            .all(|os| status.completed.contains(os) || self.waiting_on_peers.contains(os))
            && let Some(pin) = status.pinned.take()
        {
            let previous = self
                .budget_retry
                .as_ref()
                .filter(|retry| retry.commit == pin)
                .map(|retry| retry.missing);
            let exhausted = status.blocked.is_some();
            let due = exhausted
                && !self.pin_failed
                && self.broken.is_none()
                && self.pin_missing > 0
                && previous.is_none_or(|missing| self.pin_missing < missing);
            self.budget_retry = (exhausted && !self.pin_failed).then_some(BudgetRetry {
                commit: pin,
                missing: self.pin_missing,
                due,
            });
        }
    }
}

#[cfg(test)]
#[path = "candidate_retry_tests.rs"]
mod tests;
