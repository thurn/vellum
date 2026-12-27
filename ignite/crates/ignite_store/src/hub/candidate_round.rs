//! A candidate is pinned across all of the fleet's verifier processes. Its receipts,
//! progress and CPU reservations survive restarts of the hub and the workers.

use rusqlite::{Connection, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

use ignite_core::config::Os;
use ignite_core::ids::{CheckName, Commit, MachineId};
use ignite_core::protocol::hub::ResultKey;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::{Command, Policy, Reply, Status};
use ignite_core::tipround::{
    AcceptedLanding, CandidateDecision, CandidateRound, CandidateWindow, EarlyCut, TipCandidate,
    native::Schedule, should_cut_candidate,
};

use super::tip_candidate::{CANDIDATE_KEY, see_candidate};
use super::{incidents, meta, results::parse};
use crate::{Result, StoreError};

#[path = "candidate_attempt.rs"]
mod attempt;
#[path = "candidate_builds.rs"]
mod builds;
#[path = "candidate_defer.rs"]
mod defer;
#[path = "candidate_harness.rs"]
mod harness;
#[path = "candidate_retry.rs"]
mod retry;
#[path = "candidate_shares.rs"]
mod shares;
#[path = "candidate_train.rs"]
mod trains;
#[path = "candidate_witnesses.rs"]
mod witnesses;
pub(super) use attempt::canonical;
pub(super) use trains::joined;
pub use witnesses::accept_catches;
pub(super) use witnesses::required as displaced;

const KEY: &str = "shared_candidate";
const POLICY: &str = "candidate_policy";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct State {
    status: Status,
    train_pin: Option<ignite_core::tipround::shared::train::Pin>,
    /// Includes every commit since master, even a blocked prefix that a retry extends.
    pin_history: Vec<Commit>,
    through: Option<Commit>,
    attempts: BTreeMap<Os, u64>,
    last_record: Option<i64>,
    measured_cpu_s: f64,
    started: BTreeMap<Os, Timestamp>,
    last_master: Option<Commit>,
    waiting_on_peers: BTreeSet<Os>,
    uncached_passes: BTreeMap<Os, Vec<ResultKey>>,
    broken: Option<Commit>,
    /// The newest `staging` commit at which a verifier reported every build check passing.
    built: Option<Commit>,
    reserved: BTreeMap<Os, BTreeSet<CheckName>>,
    retry_blocked: bool,
    urgent_after_pin: bool,
    /// An abandoned round can wake its assigned verifier once. A new SHA
    /// cancels the wakeup and receives a separate allowance.
    retry_platform: Option<Os>,
    /// Whether a verifier of the current pin reported a failed check or a broken build.
    pin_failed: bool,
    /// The checks without a verdict that the verifiers of the current pin reported.
    pin_missing: u64,
    /// Attempts in a row each platform began on this pin after one that reserved no check.
    /// See [`State::note_attempt`].
    idle_attempts: BTreeMap<Os, u32>,
    /// The last pin that stopped only because the CPU budget ran out, and how many checks
    /// it left without a verdict. See [`State::settle`].
    budget_retry: Option<retry::BudgetRetry>,
    /// This pin's reservations per platform, in CPU seconds at the platform's price.
    reserved_by: BTreeMap<Os, f64>,
    /// The verifiers' own estimates for the checks admitted on this pin, before pricing.
    estimated_by: BTreeMap<Os, f64>,
    /// CPU seconds the records show each canonical host spent on this pin (checks and builds).
    measured_by: BTreeMap<Os, f64>,
    /// CPU seconds the records show each canonical host spent running checks (`verb = 'tip'`)
    /// on this pin, excluding product builds (`verb = 'build'`). Used to price check estimates.
    measured_checks_by: BTreeMap<Os, f64>,
    /// `reserved_by` when each platform's current attempt began.
    attempt_base: BTreeMap<Os, f64>,
    /// Largest priced demand each platform has asked for on this pin. Finalized into `demand`
    /// when the platform settles so a small build-phase reservation cannot shrink its share.
    pin_demand: BTreeMap<Os, f64>,
    /// The priced cost of the checks each platform last asked for. Kept across pins.
    demand: BTreeMap<Os, f64>,
    /// Measured check CPU seconds per estimated CPU second, per platform. Kept across pins.
    prices: BTreeMap<Os, f64>,
    /// Schema version of `prices`; `0` means legacy prices that included build CPU.
    price_version: u8,
}

/// Preserve the original acceptance time for staging landings that predate receipts.
/// Only the new table is written, so older hubs can still read all prior data.
pub(super) fn backfill(tx: &rusqlite::Transaction<'_>) -> Result<()> {
    tx.execute_batch(
        "INSERT OR IGNORE INTO candidate_receipts(commit_sha, accepted_at)
         SELECT json_extract(landed, '$.commits[#-1]'), min(landed_at)
         FROM tickets WHERE landed_at IS NOT NULL AND json_extract(landed, '$.commits[#-1]') IS NOT NULL
         GROUP BY json_extract(landed, '$.commits[#-1]');",
    )?;
    Ok(())
}

pub fn policy(conn: &Connection) -> Result<Option<Policy>> {
    meta::get(conn, POLICY)
}

pub(crate) fn put_policy(conn: &Connection, policy: &Policy) -> Result<()> {
    meta::put(conn, POLICY, policy)
}

pub fn enabled(conn: &Connection) -> Result<bool> {
    Ok(policy(conn)?.is_some_and(|policy| policy.candidate.enabled))
}

pub fn train_enabled(conn: &Connection) -> Result<bool> {
    Ok(policy(conn)?.is_some_and(|policy| policy.train.is_some()))
}

pub fn publish(conn: &Connection, policy: &Policy) -> Result<()> {
    publish_schedules(conn, policy, &[], Timestamp::EPOCH)
}

pub fn publish_schedules(
    conn: &Connection,
    policy: &Policy,
    schedules: &[Schedule],
    now: Timestamp,
) -> Result<()> {
    publish_dispatch(conn, policy, schedules, &policy.rotation, now).map(|_| ())
}

/// False keeps the previous policy in force. Retry the same publication
/// after verifiers have drained the journal and proved staging is safe.
pub fn publish_dispatch(
    conn: &Connection,
    policy: &Policy,
    schedules: &[Schedule],
    rotations: &BTreeSet<String>,
    now: Timestamp,
) -> Result<bool> {
    let tx = rusqlite::Transaction::new_unchecked(conn, TransactionBehavior::Immediate)?;
    let policy = &super::train::held_budget::admit(&tx, policy)?;
    if !trains::publish(&tx, policy, now)? {
        tx.commit()?;
        return Ok(false);
    }
    super::audits::nightly::reserve_matrices(&tx, &policy.matrix_minutes)?;
    super::tip_coverage::rotation::publish(&tx, policy, schedules, rotations, now)?;
    if !policy.candidate.enabled && enabled(&tx)? {
        tx.execute("DELETE FROM meta WHERE key = ?1", [KEY])?;
        if let Some(mut selected) = super::tips::candidate(&tx)? {
            selected.retry_on_new_tip = true;
            meta::put(&tx, CANDIDATE_KEY, &selected)?;
        }
    }
    put_policy(&tx, policy)?;
    tx.commit()?;
    Ok(true)
}

/// The part of [`State`] that [`status`] reads.
#[derive(Default, Deserialize)]
#[serde(default)]
struct StatusOnly {
    status: Status,
}

pub fn status(conn: &Connection) -> Result<Option<Status>> {
    let Some(policy) = policy(conn)? else {
        return Ok(None);
    };
    // The stored state also holds every reserved check, megabytes on a busy hub. The dashboard
    // reads this on every render, so only the status is decoded.
    let mut status = meta::get::<StatusOnly>(conn, KEY)?
        .unwrap_or_default()
        .status;
    if policy.train.is_some() {
        status.train = Some(Box::new(super::train::status(conn)?));
    } else if incidents::enabled(&policy) {
        status.recovery = incidents::current(conn)?.map(|issue| issue.view);
    }
    status.policy = policy;
    Ok(Some(status))
}

/// Called in the same transaction that accepts a landed report and frees its worker.
pub fn accept(conn: &Connection, commit: &Commit, accepted: Timestamp, repair: bool) -> Result<()> {
    conn.execute(
        "INSERT INTO candidate_receipts(commit_sha,accepted_at,urgent,train_pending)
         VALUES (?1,?2,?3,?4)
         ON CONFLICT(commit_sha) DO UPDATE SET
           accepted_at = coalesce(candidate_receipts.accepted_at,excluded.accepted_at),
           urgent = coalesce(candidate_receipts.urgent,excluded.urgent),
           train_pending = coalesce(candidate_receipts.train_pending,excluded.train_pending)",
        params![
            commit.as_str(),
            accepted.to_string(),
            repair.then_some("repair"),
            train_enabled(conn)?.then_some(1),
        ],
    )?;
    Ok(())
}

fn receipts(
    conn: &Connection,
    history: &[Commit],
) -> Result<(Vec<AcceptedLanding>, Option<EarlyCut>)> {
    let commits =
        serde_json::to_string(history).map_err(|error| StoreError::Invalid(error.to_string()))?;
    let mut query = conn.prepare_cached(
        "SELECT commit_sha,accepted_at,urgent FROM json_each(?1) h JOIN candidate_receipts r
         ON h.value = r.commit_sha ORDER BY h.key",
    )?;
    let mut pending = Vec::new();
    let mut urgent = None;
    let mut rows = query.query([commits])?;
    while let Some(row) = rows.next()? {
        if let Some(at) = row.get::<_, Option<String>>(1)? {
            pending.push(AcceptedLanding {
                commit: parse("commit", &row.get::<_, String>(0)?)?,
                accepted_at: parse("landing acceptance", &at)?,
            });
        }
        if let Some(reason) = row.get::<_, Option<String>>(2)? {
            let cut = serde_json::from_value(serde_json::Value::String(reason))
                .map_err(|e| StoreError::Invalid(e.to_string()))?;
            if urgent.is_none() || cut != EarlyCut::Repair {
                urgent = Some(cut);
            }
        }
    }
    Ok((pending, urgent))
}

/// A stale poll cannot replace a cut made by another verifier. Only arrivals after
/// that cut count toward the next round, including those accepted during bisection.
impl State {
    fn accept_history(
        &mut self,
        conn: &Connection,
        now: Timestamp,
        master: &Commit,
        staging: &Commit,
        history: &[Commit],
    ) -> Result<bool> {
        if master != staging && history.last() != Some(staging) {
            return Err(StoreError::Rejected(
                "the staging history is incomplete".into(),
            ));
        }
        let s = &mut self.status;
        if let Some(pin) = s.pinned.as_ref() {
            let promoted = pin == master
                || conn.query_row(
                    "SELECT EXISTS(SELECT 1 FROM tips WHERE commit_sha=?1 AND state='verified')",
                    [pin.as_str()],
                    |row| row.get::<_, bool>(0),
                )?;
            if promoted {
                self.last_master = s.pinned.take();
            }
        }
        // A poll can have read staging before another daemon finished the last
        // search or promoted the commit. Such a snapshot must never nominate an
        // older SHA, discard pending receipts or reopen a finished candidate.
        if self
            .last_master
            .as_ref()
            .is_some_and(|previous| history.contains(previous))
            || self
                .through
                .as_ref()
                .is_some_and(|through| through != master && !history.contains(through))
            || s.latest_pending
                .as_ref()
                .or(self.through.as_ref())
                .is_some_and(|latest| latest != master && !history.contains(latest))
        {
            return Ok(false);
        }
        if incidents::enabled(&s.policy) {
            incidents::advance(conn, master, now)?;
        }
        if self.through.as_ref() == Some(master) {
            self.retry_blocked = false;
            self.status.completed.clear();
            self.status.blocked = None;
            self.broken = None;
            self.retry_platform = None;
        }
        self.last_master = Some(master.clone());
        Ok(true)
    }

    /// Remembers `built`, a commit where a verifier saw every build check pass, when it is newer
    /// than the one remembered.
    fn note_built(&mut self, built: Option<&Commit>, history: &[Commit]) {
        let Some(built) = built else {
            return;
        };
        let at = |commit: &Commit| history.iter().position(|sha| sha == commit);
        let newer = self
            .built
            .as_ref()
            .is_none_or(|known| match (at(known), at(built)) {
                (Some(known), Some(built)) => built > known,
                (None, Some(_)) => true,
                _ => false,
            });
        if newer {
            self.built = Some(built.clone());
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn poll(
        &mut self,
        conn: &Connection,
        now: Timestamp,
        master: &Commit,
        staging: &Commit,
        history: &[Commit],
        platform: Os,
        built: Option<&Commit>,
        revert: bool,
    ) -> Result<Option<Commit>> {
        if !self.accept_history(conn, now, master, staging, history)? {
            return Ok(None);
        }
        let unavailable = retry::unavailable_platforms(conn, now)?;
        self.settle(&unavailable);
        self.note_built(built, history);
        let s = &mut self.status;
        let offset = self
            .through
            .as_ref()
            .and_then(|last| history.iter().position(|sha| sha == last))
            .map_or(0, |i| i + 1);
        if s.pinned.is_some() && offset == 0 {
            return Ok(None);
        }
        let waiting = &history[offset..];
        let (pending, mut urgent) = receipts(conn, waiting)?;
        if self.retry_blocked || (self.urgent_after_pin && !waiting.is_empty()) {
            urgent = Some(EarlyCut::Operator);
        }
        if revert && !waiting.is_empty() {
            urgent = Some(EarlyCut::Revert);
        }
        if let Some(broken) = &self.broken
            && let Some(built) = built
            && let (Some(bad), Some(good)) = (
                history.iter().position(|c| c == broken),
                history.iter().position(|c| c == built),
            )
            && good > bad
        {
            urgent = Some(EarlyCut::BuildRestored);
        }
        s.oldest_pending = pending.iter().map(|landing| landing.accepted_at).min();
        s.latest_pending = waiting.last().cloned();
        s.waiting = pending.len();
        s.urgent = urgent;
        let round =
            s.pinned
                .as_ref()
                .map_or(CandidateRound::Idle, |commit| CandidateRound::Pinned {
                    commit,
                    work_due: !s.completed.contains(&platform),
                });
        let decision = match retry::cut(conn, self.budget_retry.as_ref(), s, master, history)? {
            Some(commit) => CandidateDecision::Cut(commit),
            None => should_cut_candidate(
                &s.policy.candidate,
                now,
                CandidateWindow {
                    master,
                    staging,
                    pending: &pending,
                    round,
                    urgent,
                },
            ),
        };
        match decision {
            CandidateDecision::Cut(commit) => {
                if incidents::enabled(&s.policy) {
                    let (all, _) = receipts(conn, history)?;
                    incidents::start(conn, master, history, all.first(), &commit, now)?;
                }
                see_candidate(conn, &commit, None, now)?;
                meta::put(conn, CANDIDATE_KEY, &TipCandidate::staging(commit.clone()))?;
                if self.through.as_ref() != Some(&commit) {
                    self.retry_platform = None;
                }
                self.pin_history = witnesses::prefix(history, &commit);
                self.through = Some(commit.clone());
                if urgent == Some(EarlyCut::BuildRestored) {
                    self.broken = None;
                }
                self.waiting_on_peers.clear();
                self.uncached_passes.clear();
                self.attempts.clear();
                if self.retry_platform.is_none() {
                    self.reset_allowance(conn)?;
                }
                let s = &mut self.status;
                *s = Status {
                    policy: s.policy.clone(),
                    pinned: Some(commit.clone()),
                    reserved_cpu_s: s.reserved_cpu_s,
                    ..Status::default()
                };
                self.start_pin();
                Ok(Some(commit))
            }
            CandidateDecision::Join(commit) => Ok(Some(commit)),
            _ => Ok(None),
        }
    }

    fn assigned(&self, platform: Os) -> bool {
        self.status
            .policy
            .candidate
            .canonical_hosts
            .contains_key(&platform)
    }

    fn require_active(&self, commit: &Commit, platform: Os) -> Result<()> {
        if self.status.pinned.as_ref() != Some(commit)
            || self.status.completed.contains(&platform)
            || !self.assigned(platform)
        {
            return Err(StoreError::Rejected(format!(
                "no active candidate {commit} for {platform}"
            )));
        }
        Ok(())
    }

    fn exchange(
        &mut self,
        commit: &Commit,
        platform: Os,
        passed: &[ResultKey],
    ) -> Result<Vec<ResultKey>> {
        self.require_active(commit, platform)?;
        if passed
            .iter()
            .any(|key| key.platform.is_some_and(|os| os != platform))
        {
            return Err(StoreError::Rejected(
                "a verifier reported another platform's check".into(),
            ));
        }
        self.uncached_passes.insert(platform, passed.to_vec());
        Ok(self
            .uncached_passes
            .iter()
            .filter(|(os, _)| **os != platform)
            .flat_map(|(_, keys)| keys.iter().cloned())
            .collect())
    }

    fn urgent(&mut self, conn: &Connection, commit: &Commit, reason: EarlyCut) -> Result<()> {
        // A blocked round normally waits for the next staging change.
        // An operator may explicitly retry it after adjusting the budget.
        if reason == EarlyCut::Operator
            && (self.status.blocked.is_some() || !self.status.completed.is_empty())
            && self.status.pinned.is_none()
            && self.through.as_ref() == Some(commit)
        {
            self.retry_blocked = true;
        }
        let value = serde_json::to_value(reason).map_err(|e| StoreError::Invalid(e.to_string()))?;
        conn.execute(
            "INSERT INTO candidate_receipts(commit_sha,urgent) VALUES (?1,?2)
                ON CONFLICT(commit_sha) DO UPDATE SET urgent=excluded.urgent",
            params![commit.as_str(), value.as_str()],
        )?;
        Ok(())
    }
}

pub fn apply_by(
    conn: &mut Connection,
    machine: &MachineId,
    command: &Command,
    now: Timestamp,
) -> Result<Reply> {
    execute(conn, Some(machine), command, now, None)
}

/// Ticket ownership changes commit with the definitive staging decision.
pub type Handoff = fn(&mut rusqlite::Transaction<'_>, Timestamp) -> Result<()>;

pub fn apply_with_handoff(
    conn: &mut Connection,
    machine: &MachineId,
    command: &Command,
    now: Timestamp,
    handoff: Handoff,
) -> Result<Reply> {
    execute(conn, Some(machine), command, now, Some(handoff))
}

/// Simulations use a private database without a fleet registration.
pub fn apply(conn: &mut Connection, command: &Command, now: Timestamp) -> Result<Reply> {
    execute(conn, None, command, now, None)
}

fn execute(
    conn: &mut Connection,
    machine: Option<&MachineId>,
    command: &Command,
    now: Timestamp,
    handoff: Option<Handoff>,
) -> Result<Reply> {
    if matches!(command, Command::Recovery) {
        if let Some(policy) = policy(conn)?.filter(|p| p.train.is_some()) {
            return Ok(Reply {
                budget: super::train::held_budget::in_force(conn, &policy)?,
                draining: super::train::status(conn)?
                    .rollback
                    .filter(|r| !matches!(r, ignite_core::tipround::shared::train::Rollback::Safe))
                    .map(|_| Box::new(policy)),
                ..Reply::default()
            });
        }
        let failed_tip = super::tips::latest_failed_tip(conn)?;
        let unowned_failures = match &failed_tip {
            Some(commit) => super::tips::unowned_failure_count(conn, commit)?,
            None => 0,
        };
        return Ok(Reply {
            recovery: incidents::current(conn)?.map(|issue| issue.view),
            built: meta::get::<State>(conn, KEY)?.and_then(|state| state.built),
            failed_tip,
            unowned_failures,
            ..Reply::default()
        });
    }
    let mut tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let policy = policy(&tx)?
        .filter(|p| p.candidate.enabled)
        .ok_or_else(|| StoreError::Rejected("shared candidate rounds are disabled".into()))?;
    let prior = meta::get::<State>(&tx, KEY)?.unwrap_or_default();
    if policy.train.is_some() || matches!(command, Command::Train(_)) {
        let reply = match trains::apply(&mut tx, machine, command, policy, prior, now) {
            Ok(reply) => reply,
            Err(error) => {
                drop(tx);
                trains::keep_refusal(conn, command, &error, now)?;
                return Err(error);
            }
        };
        if trains::settles_staging(command) {
            let assign = handoff
                .ok_or_else(|| StoreError::Rejected("missing staging repair handler".into()))?;
            assign(&mut tx, now)?;
        }
        tx.commit()?;
        return Ok(reply);
    }
    let command = prior.checked(command)?;
    if let Some(machine) = machine {
        attempt::validate_writer(&tx, machine, command, &policy)?;
    }
    let mut state = prior.clone();
    state.status.policy = policy;
    state.migrate_prices();
    if matches!(
        command,
        Command::Probe { .. }
            | Command::Reserve { .. }
            | Command::Finished { .. }
            | Command::Blocked { .. }
    ) {
        state.observe_costs(&tx)?;
    }
    let mut result = dispatch(&tx, &mut state, machine, command, now);
    if let Ok(reply) = &mut result
        && let Command::Poll { platform, .. } = command
        && reply.selected.is_some()
        && state.retry_platform == Some(*platform)
    {
        state.retry_platform = None;
        reply.recovery = incidents::current(&tx)?.map(|issue| issue.view);
    }
    let persist = result.is_ok() || matches!(command, Command::Confirm { .. });
    if persist
        && incidents::enabled(&state.status.policy)
        && matches!(
            command,
            Command::Begin { .. }
                | Command::Confirm { .. }
                | Command::Waiting { .. }
                | Command::Finished { .. }
                | Command::Blocked { .. }
        )
        && let Some(pin) = prior.status.pinned.as_ref()
        && state.status.pinned.is_none()
    {
        incidents::finished(&tx, pin, state.broken.as_ref() == Some(pin), now)?;
    }
    if persist && state != prior {
        meta::put(&tx, KEY, &state)?;
        tx.commit()?;
    } else if result.is_ok() {
        tx.commit()?;
    }
    result
}

#[cfg(test)]
#[path = "candidate_round_tests.rs"]
mod tests;

pub use retry::{retry, retry_hosts};

fn dispatch(
    tx: &Connection,
    state: &mut State,
    machine: Option<&MachineId>,
    command: &Command,
    now: Timestamp,
) -> Result<Reply> {
    let mut reply = Reply::default();
    match command {
        Command::Attempt { .. } => unreachable!("already unwrapped"),
        Command::Probe { platform, checks } => {
            reply = state.reserve_probe(tx, *platform, checks, now)?;
        }
        Command::Confirm {
            commit,
            platform,
            uncached,
            waived,
            advisories,
            nightly,
        } => {
            state.require_active(commit, *platform)?;
            if state.pin_failed {
                state.waiting_on_peers.insert(*platform);
                state.settle(&retry::unavailable_platforms(tx, now)?);
                return Err(StoreError::Rejected(
                    "candidate results changed before promotion".into(),
                ));
            }
            harness::confirm_uncached(state, uncached)?;
            if !nightly.is_empty() || !advisories.is_empty() {
                harness::confirm(tx, state, commit, *platform, nightly, advisories)?;
            }
            if !waived.is_empty() {
                reply.waiver_confirmation = Some(super::tip_coverage::waiver::confirm(
                    tx, machine, commit, *platform, waived, now,
                )?);
            }
        }
        Command::Begin { commit, platform } => {
            reply.waivers = super::tip_coverage::waiver::available(tx, now)?;
            reply.serial = Some(state.begin(tx, commit, *platform, now)?);
            reply.displaced_catches = Some(witnesses::for_attempt(tx, state)?);
            state.started.insert(*platform, now);
        }
        Command::Advanced {
            watermark, master, ..
        } => state.advanced(tx, watermark, master, now)?,
        Command::Restored { commit, platform } => {
            state.require_active(commit, *platform)?;
            incidents::restored(tx, commit, now)?;
            state.broken = None;
        }
        Command::OffBuilds { .. } | Command::BuildPassed { .. } => {
            return builds::handle(tx, state, machine, command, now);
        }
        Command::Recovery => unreachable!("read handled above"),
        Command::Urgent {
            commit,
            reason,
            staging,
        } => {
            if *reason == EarlyCut::Operator {
                if staging.as_ref().is_some_and(|current| current != commit)
                    && !(state.status.pinned.is_none()
                        && state.through.as_ref() == Some(commit)
                        && !state.status.completed.is_empty())
                {
                    return Err(StoreError::Rejected(
                        "the requested commit is neither staging nor the blocked pin".into(),
                    ));
                }
                if state.status.pinned.as_ref() == Some(commit) {
                    state.urgent_after_pin = true;
                }
            }
            state.urgent(tx, commit, *reason)?;
        }
        Command::Poll {
            master,
            staging,
            history,
            platform,
            built,
            revert,
        } => {
            if state.assigned(*platform) {
                reply.selected = state.poll(
                    tx,
                    now,
                    master,
                    staging,
                    history,
                    *platform,
                    built.as_ref(),
                    *revert,
                )?;
                reply.pending_cut = state.status.urgent;
                reply.watermark = state.watermark(master, history);
            }
        }
        _ => return record(tx, state, machine, command, now),
    }
    Ok(reply)
}

fn record(
    tx: &Connection,
    state: &mut State,
    machine: Option<&MachineId>,
    command: &Command,
    now: Timestamp,
) -> Result<Reply> {
    let mut reply = Reply::default();
    match command {
        Command::Harness {
            commit,
            platform,
            faults,
        } => {
            state.require_active(commit, *platform)?;
            reply.advisories = harness::exchange(tx, state, commit, *platform, faults, now)?;
        }
        Command::Evidence {
            commit,
            platform,
            passed,
        } => {
            reply.passed = state.exchange(commit, *platform, passed)?;
        }
        Command::Defer {
            commit,
            platform,
            check,
        } => {
            state.require_active(commit, *platform)?;
            let result = defer::decide(tx, &state.status.policy, check, machine, now)?;
            if result == ignite_core::tipround::shared::Disposition::Off {
                // This verifier must relist the same SHA, even when another
                // host finishes its search first. Keep existing reservations.
                state.waiting_on_peers.remove(platform);
            }
            reply.disposition = Some(result);
        }
        Command::Waiting { commit, platform } => {
            if state.status.pinned.as_ref() == Some(commit) {
                state.waiting_on_peers.insert(*platform);
                state.settle(&retry::unavailable_platforms(tx, now)?);
            }
        }
        Command::Blocked {
            commit,
            platform,
            broken_build,
            ..
        }
        | Command::Finished {
            commit,
            platform,
            broken_build,
        } => {
            if state.status.pinned.as_ref() == Some(commit)
                && !state.status.completed.contains(platform)
            {
                if let Command::Blocked {
                    obstacles, omitted, ..
                } = command
                {
                    incidents::blocked(tx, commit, *platform, obstacles, *omitted)?;
                    state.note_obstacles(obstacles, *omitted);
                } else {
                    // A finished verifier says nothing about which checks lack a verdict.
                    state.pin_failed = true;
                }
                if *broken_build {
                    state.pin_failed = true;
                    state.broken = Some(commit.clone());
                }
                state.status.completed.insert(*platform);
                state.settle_costs(*platform);
                state.settle(&retry::unavailable_platforms(tx, now)?);
            }
        }
        Command::Nightly {
            commit,
            platform,
            checks,
        } => {
            state.require_active(commit, *platform)?;
            reply.nightly = Some(super::tip_coverage::rotation::select(
                tx,
                &state.status.policy,
                commit,
                state.last_master.as_ref(),
                *platform,
                checks,
            )?);
        }
        Command::Reserve {
            commit,
            platform,
            checks,
        } => {
            state.require_active(commit, *platform)?;
            state.waiting_on_peers.remove(platform);
            reply = state.reserve(*platform, checks, &retry::unavailable_platforms(tx, now)?)?;
            if checks.is_empty() && state.status.policy.protected.is_some() {
                reply.revert_first = Some(state.status.policy.candidate.revert_first);
            }
        }
        _ => unreachable!("read or control command already handled"),
    }
    Ok(reply)
}
