//! The evidence a train round reports before it builds anything.
//!
//! A round used to send its evidence to the hub only when it ended. On release train 6,
//! generation 3 began verifying after a repair, and its first macOS round spent 40 minutes
//! listing, building and waiting for cores before it reported 25,302 verdicts, all but 10 of
//! them cached. Until then the hub showed no verdict and no rate for the generation. The round
//! now reports the passes it found in the results cache as soon as its selection is made. The
//! hub keeps every verdict of a generation and only ever adds to them, so the round's own report
//! at its end replaces this one.

use std::collections::{HashMap, HashSet};

use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::tipround::shared::train::{Action, Evidence};

use super::super::{TipRun, TipVerifier};
use super::send;
use crate::server::Context;

/// `evidence` with the passes in `cached` of the required checks that have no verdict yet, or
/// `None` when that adds nothing or answers every required check. A complete report is left to
/// the round's end, where the hub settles the generation from it. A cached failure is left to
/// the round's end too, which reports a failed build apart from other failures.
pub(super) fn with_cached_passes(
    evidence: &Evidence,
    cached: &HashMap<ResultKey, TipRun>,
) -> Option<Evidence> {
    let settled: HashSet<&ResultKey> = evidence.passed.iter().chain(&evidence.failed).collect();
    let passes: Vec<ResultKey> = evidence
        .required
        .iter()
        .filter(|key| !settled.contains(key))
        .filter(|key| {
            cached
                .get(*key)
                .is_some_and(|run| run.outcome == Outcome::Pass)
        })
        .cloned()
        .collect();
    let answered = settled.len() + passes.len();
    if passes.is_empty() || answered >= evidence.required.len() {
        return None;
    }
    let mut interim = evidence.clone();
    interim.passed.extend(passes);
    Some(interim)
}

impl TipVerifier {
    /// Reports `evidence` with the cached passes found for this round (see
    /// [`with_cached_passes`]). Best effort: the round goes on whatever the hub answers, and
    /// reports again when it ends. Also hands the round's obligations and cached passes to the
    /// posts it makes while it runs (see `partial`), which repeat any this report could not
    /// deliver.
    pub(super) fn report_cached(
        &self,
        ctx: &Context,
        evidence: &Evidence,
        cached: &HashMap<ResultKey, TipRun>,
    ) {
        let Some(attempt) = self.train.as_ref() else {
            return;
        };
        attempt
            .partial
            .list(attempt.relisted, &evidence.required, cached);
        let Some(interim) = with_cached_passes(evidence, cached) else {
            return;
        };
        let verdicts = interim.passed.len() + interim.failed.len();
        let relisted = attempt.relisted;
        let sent = attempt.claim.with_lease(ctx, |lease| {
            send(
                ctx,
                Action::Evidence {
                    lease,
                    evidence: interim,
                    relisted,
                },
            )
        });
        match sent {
            Ok(_) => eprintln!(
                "ignite: train {} generation {} on {}: reported {verdicts} of {} verdicts before \
                 running checks",
                evidence.pin.train.0,
                evidence.pin.generation,
                evidence.platform,
                evidence.required.len(),
            ),
            Err(error) => eprintln!(
                "ignite: train {} generation {} on {}: could not report the cached verdicts \
                 early: {error}",
                evidence.pin.train.0, evidence.pin.generation, evidence.platform,
            ),
        }
    }
}
