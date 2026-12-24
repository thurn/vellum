//! What a train round does with the witnesses it was given and with listings it still lacks.

use std::collections::BTreeSet;

use ignite_core::ids::{CheckName, Commit};
use ignite_core::tipround::shared::train::{Evidence, Pin};

use super::super::{TipVerifier, Unlisted, machines};
use crate::server::Context;

/// Logs what a train round that ended waiting still waits for, as a round outside a train does.
pub(in crate::tip) fn log_waiting(pin: &Pin, checks: &[CheckName]) {
    eprintln!(
        "ignite: train {} generation {} at {} waits for {} checks ({})",
        pin.train.0,
        pin.generation,
        pin.head,
        checks.len(),
        machines::waiting_summary(checks)
    );
}

impl TipVerifier {
    /// Takes the checks of families that run after `master` moves out of the displaced catches
    /// this round must pass, and reports them in `evidence` as dropped, so the hub does not ask
    /// for them again. The sweep runs them.
    ///
    /// A train lists such a family only when a displaced catch or an open regression names one
    /// of its checks. Without the name the round neither lists the check nor can select it.
    pub(super) fn leave_to_sweep(&mut self, evidence: &mut Evidence) {
        let nightly = self.work.after_master_families();
        let (left, kept): (BTreeSet<_>, BTreeSet<_>) = std::mem::take(&mut self.displaced_catches)
            .into_iter()
            .partition(|check| nightly.contains(check.family()));
        self.displaced_catches = kept;
        evidence.dropped_witnesses.extend(left);
        evidence.dropped_witnesses.sort();
        evidence.dropped_witnesses.dedup();
    }

    /// Records in `evidence`, and logs, the witnesses whose family's complete listing no longer
    /// names them. Returns whether the last round of this generation on this platform ended
    /// with a listing still missing.
    pub(super) fn drop_witnesses(
        &self,
        evidence: &mut Evidence,
        dropped: &mut Vec<CheckName>,
    ) -> bool {
        for witness in dropped.iter() {
            eprintln!(
                "ignite: train {} generation {} no longer requires {witness}: the complete \
                 listing of {} does not name it",
                evidence.pin.train.0,
                evidence.pin.generation,
                witness.family()
            );
        }
        evidence.dropped_witnesses.append(dropped);
        evidence.dropped_witnesses.sort();
        evidence.dropped_witnesses.dedup();
        self.train.as_ref().is_some_and(|a| a.resumed) && !evidence.listing_complete
    }

    /// `report_unlisted` leaves out a family this machine does not run. One that still keeps the
    /// train waiting a round later (`waited`) is reported once anyway, so that a train never
    /// waits in silence for a listing that may never come.
    pub(super) fn report_still_unlisted(
        &mut self,
        ctx: &Context,
        tip: &Commit,
        unlisted: &[Unlisted],
        waited: bool,
    ) {
        for missing in unlisted
            .iter()
            .filter(|missing| waited && !missing.reportable)
        {
            self.report_stuck(ctx, tip, &missing.name, None, &missing.message);
        }
    }
}
