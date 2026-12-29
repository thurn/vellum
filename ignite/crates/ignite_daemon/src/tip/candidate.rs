//! Automatic tip rounds use the same candidate until it is promoted or a newer landing may
//! fix a blocker. This lets required native checks meet at one commit during active landings.

use std::path::Path;
use std::sync::{Mutex, PoisonError};

use serde::{Deserialize, Serialize};

use ignite_core::config::Os;
use ignite_core::ids::Commit;
use ignite_core::protocol::emergency::EmergencyScope;
use ignite_core::time::Timestamp;
use ignite_core::tipround::{EarlyCut, TipCandidate, TipCandidateUpdate, shared::Command};
use ignite_core::traits::Result;

use super::TipVerifier;
use crate::server::Context;
use ignite_core::tipround::shared::train::Pin;

/// The internal verb must carry the generation as well as the commit. Two
/// trains can nominate the same SHA, and a delayed verb belongs to only one.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Selected {
    pub commit: Commit,
    pub descendant: Option<Commit>,
    pub pin: Option<Pin>,
    pub recovery: Option<ignite_core::tipround::shared::train::Operation>,
    /// The round runs the train's portable batches as a helper (see `train::portable`)
    /// instead of verifying the pin as its platform's canonical host.
    pub portable: bool,
    /// The round only fills the results cache with checks of a train that an exclusion conflict
    /// holds (see `train::held`).
    pub held: bool,
}

impl Selected {
    /// The train generation the round verifies as its platform's canonical host. A recovery
    /// or a helper's portable batches answer to their own leases, and a held train has none.
    pub(super) fn verified_pin(&self) -> Option<&Pin> {
        self.pin
            .as_ref()
            .filter(|_| self.recovery.is_none() && !self.portable && !self.held)
    }

    /// The train generation the round answers for, which ends the round when the hub moves the
    /// train off it: a verification, a search for the culprits of its failures, a recheck of a
    /// deferred landing, or the checks of a held train. The other recoveries push to a ref, and
    /// end by their own rules.
    pub(super) fn watched_pin(&self) -> Option<&Pin> {
        use ignite_core::tipround::shared::train::Operation;
        match self.recovery {
            Some(Operation::Attribute(_) | Operation::Recheck(_)) => self.pin.as_ref(),
            None if self.held => self.pin.as_ref(),
            _ => self.verified_pin(),
        }
    }

    /// A train round at `pin`'s head, verifying it or recovering `recovery`.
    pub(super) fn train(
        pin: Pin,
        recovery: Option<ignite_core::tipround::shared::train::Operation>,
    ) -> Self {
        Self {
            commit: pin.head.clone(),
            descendant: None,
            pin: Some(pin),
            recovery,
            portable: false,
            held: false,
        }
    }

    /// A round that runs checks of the held train at `pin`'s head into the results cache.
    pub(super) fn held_train(pin: Pin) -> Self {
        Self {
            held: true,
            ..Self::train(pin, None)
        }
    }
}

impl From<TipCandidate> for Selected {
    fn from(candidate: TipCandidate) -> Self {
        Self {
            descendant: candidate.failed_descendant().cloned(),
            commit: candidate.commit,
            pin: None,
            recovery: None,
            portable: false,
            held: false,
        }
    }
}

impl TipVerifier {
    pub(super) fn local_platform(&self, ctx: &Context) -> Option<Os> {
        ctx.config
            .machine(&self.host)
            .and_then(|machine| machine.os)
            .or_else(Os::current)
    }

    /// Selects the round's target before starting work. The hub compares against the
    /// selection we read so simultaneous starts agree even when their staging fetches differ.
    pub(super) fn next_candidate(&self, ctx: &Context) -> Result<Option<Selected>> {
        if self.machine_is_off() {
            return Ok(None);
        }
        if ctx.config.effective_candidate().is_some() || ctx.config.effective_train().is_some() {
            return self.shared_candidate(ctx);
        }
        Ok(self.continuous_candidate(ctx)?.map(Selected::from))
    }

    fn continuous_candidate(&self, ctx: &Context) -> Result<Option<TipCandidate>> {
        let repository = &ctx.config.repository;
        loop {
            let selected = ctx.hub.tip_candidate()?;
            let staging = ctx.git.tip(&repository.staging)?;
            let mut replacement = TipCandidate::staging(staging.clone());
            if let Some(candidate) = &selected {
                if let Some(descendant) = candidate.failed_descendant() {
                    let master = ctx.git.tip(&repository.master)?;
                    if !(candidate.retry_on_new_tip && staging != *descendant)
                        && ctx.git.is_ancestor(&candidate.commit, &staging)?
                        && ctx.git.is_ancestor(&master, &candidate.commit)?
                    {
                        return Ok(self.due(ctx, &candidate.commit).then(|| candidate.clone()));
                    }
                    if staging == *descendant {
                        replacement = TipCandidate::exhausted(descendant.clone());
                    }
                } else {
                    if candidate.commit == staging {
                        return Ok(self.due(ctx, &staging).then(|| candidate.clone()));
                    }
                    if !candidate.retry_on_new_tip
                        && ctx.git.is_ancestor(&candidate.commit, &staging)?
                    {
                        let master = ctx.git.tip(&repository.master)?;
                        if master != candidate.commit
                            && ctx.git.is_ancestor(&master, &candidate.commit)?
                        {
                            return Ok(self.due(ctx, &candidate.commit).then(|| candidate.clone()));
                        }
                    }
                }
            }
            let due = self.due(ctx, &staging);
            if !due
                && selected
                    .as_ref()
                    .and_then(TipCandidate::failed_descendant)
                    .is_none()
            {
                return Ok(None);
            }
            // Only a newer staging tip supersedes the selection. A return to the failed tip
            // after its earlier landings settled is still that tip's own search.
            let superseding = replacement.fallback.is_none();
            if update(ctx, selected, replacement.clone(), superseding)? {
                return Ok(due.then_some(replacement));
            }
        }
    }

    pub(super) fn canonical_platform(&self, ctx: &Context) -> Option<Os> {
        let os = self.local_platform(ctx)?;
        ctx.config
            .candidate_hosts()
            .get(&os)
            .is_some_and(|host| host.eq_ignore_ascii_case(&self.host))
            .then_some(os)
    }

    fn shared_candidate(&self, ctx: &Context) -> Result<Option<Selected>> {
        let Some(platform) = self.canonical_platform(ctx) else {
            // A helper sweeps `master`'s portable checks when no train batch is free for it.
            return Ok(self
                .portable_candidate(ctx)
                .or_else(|| self.helper_sweep_target(ctx)));
        };
        let repository = &ctx.config.repository;
        let staging = ctx.git.tip(&repository.staging)?;
        if ctx.config.effective_train().is_some() {
            // A canonical host the train does not need now helps with its portable batches.
            return Ok(match self.train_candidate(ctx, platform, &staging)? {
                Some(selected) => Some(selected),
                None => self.portable_candidate(ctx),
            });
        }
        let Some(reply) = self.poll_candidate(ctx, platform, staging)? else {
            return Ok(None);
        };
        // The hub inspected live grants before asking this verifier
        // to retry abandoned work. Ignore its local rest timer once.
        let retry = reply.recovery.is_some();
        if retry {
            self.require_machine_on()?;
        }
        Ok(reply
            .selected
            // Only the hub knows which platforms finished this pin. A local
            // verdict saved under the previous policy cannot satisfy a new cut.
            .filter(|commit| {
                retry || self.settled.as_ref() == Some(commit) || self.due(ctx, commit)
            })
            .map(TipCandidate::staging)
            .map(Selected::from))
    }

    /// A poll refreshes pending cuts from receipts on the current staging history,
    /// even while this platform is still verifying the pinned candidate.
    pub(super) fn poll_candidate(
        &self,
        ctx: &Context,
        platform: Os,
        staging: Commit,
    ) -> Result<Option<ignite_core::tipround::shared::Reply>> {
        let repository = &ctx.config.repository;
        let master = ctx.git.tip(&repository.master)?;
        let history = if staging == master {
            Vec::new()
        } else {
            self.work.candidate_history(ctx, &master, &staging)?
        };
        if !ctx.git.is_ancestor(&master, &staging)? {
            return Ok(None);
        }
        let poll = Command::Poll {
            master: master.clone(),
            built: self.built.clone(),
            revert: is_revert(ctx, &staging),
            staging,
            history,
            platform,
        };
        let mut reply = ctx.hub.candidate_round(&poll)?;
        if let Some(watermark) = reply.watermark.take()
            && ctx.git.is_ancestor(&watermark, &master)?
        {
            ctx.hub.candidate_round(&Command::Advanced {
                platform,
                master,
                watermark,
            })?;
            reply = ctx.hub.candidate_round(&poll)?;
        }
        Ok(Some(reply))
    }

    #[cfg(test)]
    pub(super) fn next_target(&self, ctx: &Context) -> Result<Option<Commit>> {
        Ok(self.next_candidate(ctx)?.map(|candidate| candidate.commit))
    }
}

/// A different commit selected by the hub ends the round. A retry flag, absent selection,
/// or failed read leaves the round free to continue.
pub(super) fn replacement(ctx: &Context, tip: &Commit) -> Option<Commit> {
    if ctx.config.effective_train().is_some() {
        return None;
    }
    let candidate = ctx.hub.tip_candidate().ok()??;
    (candidate.commit != *tip).then_some(candidate.commit)
}

/// How long a round running its own checks before `master` moves may continue after the hub
/// selects a different candidate. Long enough for fresh rounds to finish short checks and
/// report failures during rapid candidate churn, and short enough that a slow round on a
/// dead or reverted commit does not starve the newer candidate or hit `TIP_STALLS_AFTER`.
pub(crate) const CHECKING_GRACE_S: f64 = 900.0;

/// Whether `commit` is a revert commit (from an automatic round revert or a manual git revert).
fn is_revert(ctx: &Context, commit: &Commit) -> bool {
    ctx.git.subject(&ctx.repo, commit).is_ok_and(|subject| {
        subject.starts_with(super::revert::REVERT_PREFIX) || subject.starts_with("Revert ")
    })
}

/// The grace deadline for a particular replacement of a checking round's target.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct ReplacementGrace {
    pub by: Commit,
    pub deadline: Timestamp,
}

/// Whether a checking round whose target has been replaced by `by` should stop: either `by` is
/// a revert, upkeep has frozen landings until `master` catches up, or the round has been
/// replaced for at least [`CHECKING_GRACE_S`]. A newly observed replacement gets its own
/// deadline.
pub(super) fn checking_superseded(
    ctx: &Context,
    by: &Commit,
    grace: &mut Option<ReplacementGrace>,
) -> bool {
    if is_revert(ctx, by) {
        return true;
    }
    let now = ctx.clock.now();
    let deadline = match grace {
        Some(grace) if grace.by == *by => grace.deadline,
        _ => {
            let deadline = now.plus_seconds(CHECKING_GRACE_S);
            *grace = Some(ReplacementGrace {
                by: by.clone(),
                deadline,
            });
            deadline
        }
    };
    now >= deadline
        || ctx.hub.emergency_in_force().is_ok_and(|emergency| {
            emergency.is_some_and(|emergency| {
                emergency.scope == EmergencyScope::Landings
                    && emergency.until_master_holds.is_some()
            })
        })
}

/// The newer candidate that ends a round's own checks before they finish: once `master` has
/// reached `tip`, once a revert commit has replaced `tip`, once upkeep has frozen landings
/// until `master` catches up, or once `tip` has been replaced by a newer candidate for at least
/// [`CHECKING_GRACE_S`].
///
/// A fresh replacement alone does not end them immediately. The hub replaces a candidate as
/// soon as any machine reports a required failure at it, so that a newer landing can bring the
/// fix. On 2026-11-25 a Windows-only lint failed at every tip from 14:21 to 20:50, and every
/// landing in that time replaced the candidate within minutes and ended the other machines'
/// rounds before they ran their checks: 84 rounds between 15:40 and 21:50 ran about 5,000
/// checks between them, against some 24,000 in one full round. Breakages that landed meanwhile
/// went unseen and were found one at a time after the lint stopped failing, and the last of
/// them was reverted at 22:14, 1 h 40 min after it landed. Giving a checking round a bounded
/// grace window lets fresh rounds finish short checks and report failures at `tip`, while
/// preventing a slow round on a dead or reverted commit from running for hours and starving
/// the newer candidate. During a landings freeze, ordinary landings already wait and checking
/// rounds would spend the grace window on older commits while repairs wait to be verified.
/// A round with a failure of its own stops starting other families, finishes the family that
/// failed, and goes on to its verdict and culprit search (see `families`).
pub(super) fn ends_checks(
    ctx: &Context,
    tip: &Commit,
    grace: &Mutex<Option<ReplacementGrace>>,
) -> Option<Commit> {
    let mut grace = grace.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(by) = replacement(ctx, tip) else {
        *grace = None;
        return None;
    };
    if super::round::master_reached(ctx, tip).is_some() || checking_superseded(ctx, &by, &mut grace)
    {
        return Some(by);
    }
    None
}

/// Lets a later staging tip try all required checks when this tip has a failed or blocked
/// check. If another round has already selected a different tip, leave that selection alone.
pub(super) fn allow_newer(ctx: &Context, current: TipCandidate) -> Result<()> {
    if ctx.config.effective_candidate().is_some() {
        return Ok(());
    }
    replace(
        ctx,
        Some(current.clone()),
        TipCandidate {
            retry_on_new_tip: true,
            ..current
        },
    )?;
    Ok(())
}

/// Moves the shared candidate forward to `target` when it is absent or a strict ancestor of
/// `target`, so rounds do not spend time on commits before a revert or proven fix. Leaves a
/// candidate that is already at `target` or not an ancestor of `target` alone. A passing
/// probe at the failed descendant does not end its ancestor's round.
pub(super) fn advance_to(ctx: &Context, target: &Commit) -> Result<()> {
    if ctx.config.effective_train().is_some() {
        return Ok(());
    }
    if ctx.config.effective_candidate().is_some() {
        let reason = if is_revert(ctx, target) {
            EarlyCut::Revert
        } else {
            EarlyCut::Repair
        };
        ctx.hub.candidate_round(&Command::Urgent {
            staging: None,
            commit: target.clone(),
            reason,
        })?;
        return Ok(());
    }
    loop {
        let current = ctx.hub.tip_candidate()?;
        if let Some(candidate) = &current
            && (candidate.commit == *target
                || candidate.failed_descendant() == Some(target)
                || !ctx.git.is_ancestor(&candidate.commit, target)?)
        {
            return Ok(());
        }
        if replace(ctx, current, TipCandidate::staging(target.clone()))? {
            return Ok(());
        }
    }
}

/// Like [`advance_to`], logging any error instead of failing the caller's revert or blame step.
pub(super) fn advance_to_best_effort(ctx: &Context, target: &Commit) {
    if let Err(error) = advance_to(ctx, target) {
        eprintln!("ignite: could not advance tip candidate to {target}: {error}");
    }
}

/// Replaces the candidate if it is still `expected`. The round on `expected` calls this to
/// move the candidate itself, so the hub files none of `expected`'s failures for it.
pub(super) fn replace(
    ctx: &Context,
    expected: Option<TipCandidate>,
    replacement: TipCandidate,
) -> Result<bool> {
    update(ctx, expected, replacement, false)
}

/// Replaces the candidate if it is still `expected`. `superseding` says that a new round
/// replaces it with a newer staging tip (see [`TipCandidateUpdate::superseding`]).
fn update(
    ctx: &Context,
    expected: Option<TipCandidate>,
    replacement: TipCandidate,
    superseding: bool,
) -> Result<bool> {
    ctx.hub.update_tip_candidate(&TipCandidateUpdate {
        expected,
        replacement,
        superseding,
    })
}

/// A verifier may have spent hours working under the previous policy. Observe the
/// latest committed switch before any promotion or automatic revert.
pub(super) fn require_current_policy(ctx: &Context) -> Result<()> {
    if crate::manifests::verifier_policy_changed(ctx) {
        return Err(ignite_core::traits::Error::Conflict(
            "the candidate policy changed during verification".into(),
        ));
    }
    Ok(())
}

/// Reads the replacement grace a previous daemon saved, or none if the file is missing or
/// unreadable.
pub(super) fn load_grace(path: &Path) -> Option<ReplacementGrace> {
    let bytes = std::fs::read(path).ok()?;
    serde_json::from_slice(&bytes).ok().flatten()
}

/// Saves the replacement grace atomically, so a crash never leaves a partial file.
pub(super) fn save_grace(path: &Path, grace: Option<&ReplacementGrace>) -> std::io::Result<()> {
    let bytes = serde_json::to_vec(&grace)?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(tmp, path)
}
