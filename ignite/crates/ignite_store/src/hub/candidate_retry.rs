//! A candidate whose missing results cost more than one CPU allowance is verified again at
//! the same commit instead of being handed on to the newest staging commit.

use serde::{Deserialize, Serialize};

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::Connection;

use ignite_core::config::Os;
use ignite_core::ids::Commit;
use ignite_core::time::Timestamp;
use ignite_core::tipround::EarlyCut;
use ignite_core::tipround::shared::{Obstacle, Status, failed};

use super::{KEY, Result, State, incidents, meta};

pub(super) fn unavailable_platforms(conn: &Connection, now: Timestamp) -> Result<BTreeSet<Os>> {
    let settings = super::super::fleet_settings::settings(conn)?;
    super::super::fleet_settings::unavailable_platforms(conn, &settings, now)
}

/// Attempts in a row that reserve no check before a failed pin's platform is settled as blocked.
pub(super) const IDLE_ATTEMPTS: u32 = 3;

/// A pin to verify again at the same commit with a fresh allowance.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct BudgetRetry {
    pub(super) commit: Commit,
    pub(super) missing: u64,
    /// Whether the next cut takes this commit again instead of the newest staging commit.
    pub(super) due: bool,
}

/// A repair for a previous failure used to displace a candidate that had only run out
/// of CPU allowance. That brought new, untested changes into the next round. Finish the
/// current prefix while it makes progress. The repair receipt stays pending for the next
/// cut. A failure reported before the final verdict still lets the repair through.
pub(super) fn cut(
    conn: &Connection,
    retry: Option<&BudgetRetry>,
    status: &Status,
    master: &Commit,
    history: &[Commit],
) -> Result<Option<Commit>> {
    let Some(retry) = retry.filter(|r| r.due) else {
        return Ok(None);
    };
    if status.pinned.is_some() || retry.commit == *master || !history.contains(&retry.commit) {
        return Ok(None);
    }
    let keep = match status.urgent {
        None => true,
        Some(EarlyCut::Repair) => !super::super::tip_candidate::has_failed(conn, &retry.commit)?,
        Some(_) => false,
    };
    Ok(keep.then(|| retry.commit.clone()))
}

impl State {
    /// Counts what one verifier's terminal report left without a verdict, and notes whether
    /// any check failed. `omitted` checks without a verdict were left out of `obstacles`.
    pub(super) fn note_obstacles(&mut self, obstacles: &[Obstacle], omitted: u32) {
        let failures = obstacles
            .iter()
            .filter(|o| failed(&o.cause) || o.broken_build)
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
        self.idle_attempts.clear();
        if let Some(retry) = &mut self.budget_retry {
            retry.due = false;
        }
    }

    /// Counts the attempts in a row on `platform` that followed one that reserved no check
    /// (`idle`), and settles the platform as blocked once a pin that already failed has seen
    /// [`IDLE_ATTEMPTS`] of them.
    ///
    /// A failed pin can never promote, but it holds every later cut until each canonical
    /// verifier reports `Blocked`, `Finished` or `Waiting`. On 2026-12-14 the linux verifier
    /// failed on a check whose regression ticket was already closed by a later fix. The hub
    /// would not reopen that ticket for an older commit, so the verifier's round ended in an
    /// error before it reported anything. It began a new attempt about once a minute and
    /// reserved nothing in any of them, and an urgent operator cut waited behind the pin for
    /// half an hour. A verifier that restarts on the same pin without reserving anything makes
    /// no progress, so after a few such attempts the hub settles the platform as a `Blocked`
    /// report would have.
    pub(super) fn note_attempt(&mut self, platform: Os, idle: bool, unavailable: &BTreeSet<Os>) {
        let count = self.idle_attempts.entry(platform).or_default();
        *count = if idle { count.saturating_add(1) } else { 0 };
        if !self.pin_failed || *count < IDLE_ATTEMPTS {
            return;
        }
        self.status.blocked.get_or_insert_with(|| {
            format!(
                "{platform} began {IDLE_ATTEMPTS} attempts in a row on a failed candidate \
                 without reserving a check"
            )
        });
        self.status.completed.insert(platform);
        self.settle_costs(platform);
        self.settle(unavailable);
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
    pub(super) fn settle(&mut self, unavailable: &BTreeSet<Os>) {
        if self.status.policy.train.is_some() {
            // Only the train journal can release or replace this head.
            return;
        }
        let status = &mut self.status;
        if status.completed.is_empty() {
            return;
        }
        if status.policy.candidate.canonical_hosts.keys().all(|os| {
            status.completed.contains(os)
                || self.waiting_on_peers.contains(os)
                || unavailable.contains(os)
        }) && let Some(pin) = status.pinned.take()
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

/// A verifier that finished its own checks cannot take over a peer's
/// platform-specific work. If everyone available is waiting, retry one to let
/// it pick up the other hosts' results and finish the round.
pub fn retry_hosts(conn: &Connection, now: Timestamp) -> Result<BTreeMap<Os, String>> {
    let Some(state) = meta::get::<State>(conn, KEY)? else {
        return Ok(BTreeMap::new());
    };
    if state.status.policy.train.is_some() {
        return Ok(BTreeMap::new());
    }
    let unavailable = unavailable_platforms(conn, now)?;
    let mut hosts = state.status.policy.candidate.canonical_hosts;
    hosts.retain(|os, _| !unavailable.contains(os));
    if state.status.pinned.is_some() {
        hosts.retain(|os, _| !state.status.completed.contains(os));
        if hosts.keys().any(|os| !state.waiting_on_peers.contains(os)) {
            hosts.retain(|os, _| !state.waiting_on_peers.contains(os));
        }
    }
    Ok(hosts)
}

/// Drop abandoned assignments, keeping the pin's existing CPU debits.
/// An idle failed round can be cut again at the newest staging commit.
pub fn retry(conn: &Connection, commit: &Commit, host: &str) -> Result<bool> {
    let Some(mut state) = meta::get::<State>(conn, KEY)? else {
        return Ok(false);
    };
    if state.status.policy.train.is_some()
        || state.through.as_ref() != Some(commit)
        || !incidents::active(conn)?
    {
        return Ok(false);
    }
    let Some((&platform, _)) = state
        .status
        .policy
        .candidate
        .canonical_hosts
        .iter()
        .find(|(_, name)| name.eq_ignore_ascii_case(host))
    else {
        return Ok(false);
    };
    state.retry_platform = Some(platform);
    state.attempts.remove(&platform);
    state.uncached_passes.remove(&platform);
    if state.status.pinned.as_ref() == Some(commit) {
        state.waiting_on_peers.remove(&platform);
    } else {
        state.retry_blocked = true;
    }
    meta::put(conn, KEY, &state)?;
    Ok(true)
}

#[cfg(test)]
#[path = "candidate_retry_tests.rs"]
mod tests;
