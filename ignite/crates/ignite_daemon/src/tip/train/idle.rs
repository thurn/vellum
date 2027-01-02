//! Backoff after a canonical train round runs zero checks and adds no new verdicts.
//!
//! When a train generation stays in `Phase::Verifying` with an incomplete platform (for example,
//! because an unlisted family or held-off incomplete check leaves obligations without a verdict
//! while a repair ticket is already open), the hub keeps selecting the generation's head on every
//! poll. Repeating full listings, cache lookups and evidence uploads every couple of minutes
//! burns CPU and ties up the canonical verifier tree without making progress.
//!
//! After a canonical train round finishes with zero checks run and no new verdicts on an
//! unchanged head, the verifier backs off exponentially (starting at 5 minutes, capped at 30
//! minutes) and yields to portable helper work or a `master` sweep meanwhile. Any change to the
//! train's pin (train ID, generation or head) or repair state wakes verification at once.

use ignite_core::protocol::hub::ResultKey;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{
    Disposition, ExclusionConflict, OwedAdaptation, Phase, Pin, Record, Response,
};
use ignite_core::traits::Result;
use serde::{Deserialize, Serialize};

use super::super::candidate::Selected;
use super::super::{TipOutcome, TipVerifier, meter};
use crate::server::Context;

/// Backoff after the first zero-run, zero-verdict train round on an unchanged head (5 minutes).
pub(in crate::tip) const INITIAL_BACKOFF_S: f64 = 300.0;

/// Maximum backoff between repeated zero-run train rounds on an unchanged state (30 minutes).
pub(in crate::tip) const MAX_BACKOFF_S: f64 = 1800.0;

/// The repair-related state of an active train generation visible on `Action::Poll` and
/// `Action::Claim`. Any change here wakes a backed-off verifier immediately.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(in crate::tip) struct RepairState {
    pub phase: Phase,
    pub first_failure_at: Option<Timestamp>,
    pub defer_at: Option<Timestamp>,
    pub broken_build: Option<ResultKey>,
    pub blocked: Option<String>,
    pub exclusion_conflict: Option<ExclusionConflict>,
    pub dispositions: Vec<Disposition>,
    #[serde(default)]
    pub owed: Vec<OwedAdaptation>,
}

impl RepairState {
    /// Snapshots the active generation's repair state from a poll or claim reply.
    pub(in crate::tip) fn from_response(record: &Record, response: &Response) -> Self {
        Self {
            phase: record.phase,
            first_failure_at: record.first_failure_at,
            defer_at: record.defer_at,
            broken_build: record.broken_build.clone(),
            blocked: record.blocked.clone(),
            exclusion_conflict: record.exclusion_conflict.clone(),
            dispositions: response.dispositions.clone(),
            owed: record.owed.clone(),
        }
    }

    /// Refreshes the fields carried on `Record` after uploading evidence, preserving the
    /// `dispositions` snapshot from `Action::Claim` (which `Action::Evidence` does not resend).
    pub(in crate::tip) fn update_from_record(&mut self, record: &Record) {
        self.phase = record.phase;
        self.first_failure_at = record.first_failure_at;
        self.defer_at = record.defer_at;
        self.broken_build.clone_from(&record.broken_build);
        self.blocked.clone_from(&record.blocked);
        self.exclusion_conflict
            .clone_from(&record.exclusion_conflict);
        self.owed.clone_from(&record.owed);
    }
}

/// Persisted backoff for a canonical train generation that finished a round with zero checks
/// run and no new verdicts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(in crate::tip) struct IdleBackoff {
    pub pin: Pin,
    pub repair: RepairState,
    pub retry_at: Timestamp,
    pub rounds: u32,
}

impl IdleBackoff {
    /// Whether this backoff still suppresses verification of `record` at `now`.
    pub(in crate::tip) fn active(
        &self,
        record: &Record,
        response: &Response,
        now: Timestamp,
    ) -> bool {
        self.pin == record.pin
            && self.repair == RepairState::from_response(record, response)
            && now < self.retry_at
    }

    /// Computes the next backoff entry for `(pin, repair)` at `now`, doubling the wait on
    /// consecutive zero-run rounds of the same state up to [`MAX_BACKOFF_S`].
    pub(in crate::tip) fn next(
        previous: Option<&Self>,
        pin: Pin,
        repair: RepairState,
        now: Timestamp,
    ) -> Self {
        let rounds = previous
            .filter(|prev| prev.pin == pin && prev.repair == repair)
            .map_or(1, |prev| prev.rounds.saturating_add(1));
        let shift = rounds.saturating_sub(1).min(4);
        let wait_s = (INITIAL_BACKOFF_S * f64::from(1u32 << shift)).min(MAX_BACKOFF_S);
        Self {
            pin,
            repair,
            retry_at: now.plus_seconds(wait_s),
            rounds,
        }
    }
}

impl TipVerifier {
    /// Whether `record` is currently backed off after a zero-run, zero-verdict round on the
    /// same pin and repair state.
    pub(in crate::tip) fn train_idle_for(
        &self,
        record: &Record,
        response: &Response,
        now: Timestamp,
    ) -> bool {
        self.train_idle
            .as_ref()
            .is_some_and(|idle| idle.active(record, response, now))
    }

    /// Records or clears [`TipVerifier::train_idle`] after a canonical train verification round.
    /// Non-train rounds, recovery operations, helper rounds and `master` sweeps leave it alone.
    pub(in crate::tip) fn note_train_idle(
        &mut self,
        ctx: &Context,
        selected: &Selected,
        tally: &meter::Tally,
        outcome: &Result<TipOutcome>,
    ) {
        let Some(pin) = selected.verified_pin() else {
            return;
        };
        let Some(attempt) = &self.train else {
            return;
        };
        let previous = self.train_idle.take();
        let had_idle = previous.is_some();
        let no_progress = tally.ran == 0
            && tally.train_verdicts <= attempt.initial_verdicts
            && matches!(
                outcome,
                Ok(TipOutcome::Waiting { .. } | TipOutcome::Failed { .. })
            );
        if no_progress {
            let now = ctx.clock.now();
            let backoff = IdleBackoff::next(
                previous.as_ref(),
                pin.clone(),
                attempt.repair_state.clone(),
                now,
            );
            let wait_m = backoff.retry_at.seconds_since(now) / 60.0;
            eprintln!(
                "ignite: train {} generation {} ran 0 checks with no new verdicts; backing off \
                 for {wait_m:.0} minutes unless its head, generation or repair state changes",
                pin.train.0, pin.generation
            );
            self.train_idle = Some(backoff);
        }
        if had_idle || self.train_idle.is_some() {
            self.save(ctx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ignite_core::ids::Commit;
    use ignite_core::tipround::shared::train::{Status, TrainId, VERSION};

    fn commit(hex: &str) -> Commit {
        format!("{hex:0<40}").parse().unwrap()
    }

    fn record(generation: u64, head: &str) -> Record {
        Record {
            pin: Pin {
                train: TrainId(21),
                generation,
                head: commit(head),
            },
            expected_master: commit("aaaa000"),
            cutoff: Timestamp::EPOCH,
            cut: commit("bbbb001"),
            started_at: Timestamp::EPOCH,
            phase: Phase::Verifying,
            blocked: None,
            verification_blocks: std::collections::BTreeMap::new(),
            broken_build: None,
            first_failure_at: Some(Timestamp::EPOCH),
            defer_at: Some(Timestamp::EPOCH.plus_seconds(3600.0)),
            escalate_at: Timestamp::EPOCH.plus_seconds(7200.0),
            exclusion_conflict: None,
            owed: Vec::new(),
            retired: false,
        }
    }

    fn response(active: Record) -> Response {
        serde_json::from_value(serde_json::json!({
            "version": VERSION,
            "status": Status {
                active: Some(active),
                pending_boundary: None,
                rollback: None,
            },
        }))
        .unwrap()
    }

    #[test]
    fn backoff_doubles_until_capped_and_wakes_on_pin_or_repair_change() {
        let now = Timestamp::EPOCH;
        let rec = record(1, "7a7fb4e");
        let resp = response(rec.clone());
        let repair = RepairState::from_response(&rec, &resp);

        let first = IdleBackoff::next(None, rec.pin.clone(), repair.clone(), now);
        assert_eq!(first.rounds, 1);
        assert_eq!(first.retry_at, now.plus_seconds(INITIAL_BACKOFF_S));
        assert!(first.active(&rec, &resp, now.plus_seconds(299.0)));
        assert!(!first.active(&rec, &resp, now.plus_seconds(300.0)));

        // Any change to head, generation, or repair state wakes immediately.
        let new_head = record(1, "9999999");
        assert!(!first.active(&new_head, &response(new_head.clone()), now));
        let new_gen = record(2, "7a7fb4e");
        assert!(!first.active(&new_gen, &response(new_gen.clone()), now));
        let mut new_repair = rec.clone();
        new_repair.defer_at = Some(now.plus_seconds(5400.0));
        assert!(!first.active(&new_repair, &response(new_repair.clone()), now));

        // Consecutive idle rounds double the wait up to MAX_BACKOFF_S.
        let second = IdleBackoff::next(Some(&first), rec.pin.clone(), repair.clone(), now);
        assert_eq!(second.rounds, 2);
        assert_eq!(second.retry_at, now.plus_seconds(600.0));
        let third = IdleBackoff::next(Some(&second), rec.pin.clone(), repair.clone(), now);
        assert_eq!(third.retry_at, now.plus_seconds(1200.0));
        let fourth = IdleBackoff::next(Some(&third), rec.pin.clone(), repair.clone(), now);
        assert_eq!(fourth.retry_at, now.plus_seconds(MAX_BACKOFF_S));
        let fifth = IdleBackoff::next(Some(&fourth), rec.pin.clone(), repair, now);
        assert_eq!(fifth.retry_at, now.plus_seconds(MAX_BACKOFF_S));
    }
}
