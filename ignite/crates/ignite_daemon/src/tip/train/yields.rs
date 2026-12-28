//! Whether a release train needs this machine, which ends a sweep of deferred checks at its next
//! batch, and the record of why a sweep ended so.
//!
//! On December 28, 2026 a worker found train 55's verifier sweeping `master` after a conflict
//! that held the train was resolved, and stopped the sweep by hand. Until then neither the record
//! of a round nor its log line said why a sweep had yielded or how much it left.

use std::sync::PoisonError;

use ignite_core::ids::Commit;
use ignite_core::tipround::shared::train::{Action, Operation, Phase};
use ignite_core::tipround::{TrainNeed, Yielded};
use ignite_core::traits::Result;

use super::super::{TipOutcome, TipVerifier, meter};
use super::{remote, send};
use crate::server::Context;

impl TipVerifier {
    /// The head of the train that a sweep must yield to now. It yields first to work that
    /// requires this platform, then to portable batches, even when this canonical host has no
    /// platform checks left. The next round resumes the lease taken here.
    pub(in crate::tip) fn train_waiting(&self, ctx: &Context) -> Option<Commit> {
        let found = self.train_need(ctx, |_| true).or_else(|| {
            self.portable_candidate(ctx).map(|selected| Yielded {
                to: selected.commit,
                why: TrainNeed::PortableBatch,
            })
        })?;
        let to = found.to.clone();
        *self.yielded.lock().unwrap_or_else(PoisonError::into_inner) = Some(found);
        Some(to)
    }

    /// The head of a train that this canonical platform must cut or verify now, or that waits for
    /// a recovery operation the hub offers this machine and `recovery` accepts.
    pub(super) fn train_needs(
        &self,
        ctx: &Context,
        recovery: impl Fn(&Operation) -> bool,
    ) -> Option<Commit> {
        self.train_need(ctx, recovery).map(|need| need.to)
    }

    fn train_need(&self, ctx: &Context, recovery: impl Fn(&Operation) -> bool) -> Option<Yielded> {
        let platform = self.canonical_platform(ctx)?;
        let poll = || -> Result<Option<Yielded>> {
            let repository = &ctx.config.repository;
            let master = ctx.git.tip(&repository.master)?;
            let staging = ctx.git.tip(&repository.staging)?;
            if !ctx.git.is_ancestor(&master, &staging)? {
                return Ok(Some(Yielded {
                    to: staging,
                    why: TrainNeed::Diverged,
                }));
            }
            let history = if master == staging {
                Vec::new()
            } else {
                self.work.candidate_history(ctx, &master, &staging)?
            };
            let (reply, response) = send(
                ctx,
                Action::Poll {
                    platform,
                    master,
                    staging,
                    history,
                    remote: remote(ctx)?,
                },
            )?;
            let Some(record) = &response.status.active else {
                return Ok(None);
            };
            let why = if response.recovery.as_ref().is_some_and(&recovery) {
                TrainNeed::Recovery
            } else if record.phase == Phase::Preparing {
                TrainNeed::Cut
            } else if self.verification_wanted(ctx, &reply, &response, true) {
                TrainNeed::Verification
            } else {
                return Ok(None);
            };
            Ok(Some(Yielded {
                to: record.pin.head.clone(),
                why,
            }))
        };
        poll().unwrap_or_else(|error| {
            eprintln!("ignite: could not ask the hub whether a train needs this machine: {error}");
            None
        })
    }

    pub(super) fn take_yielded(&self) -> Option<Yielded> {
        self.yielded
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
    }

    /// Records in the round's budget why the sweep of `master` yielded, when `outcome` says that
    /// a train ended it.
    pub(super) fn note_yield(
        &self,
        master: &Commit,
        tally: &mut meter::Tally,
        outcome: &Result<TipOutcome>,
    ) {
        let Some(yielded) = self.take_yielded() else {
            return;
        };
        if !matches!(outcome, Ok(TipOutcome::Superseded { by }) if *by == yielded.to) {
            return;
        }
        let budget = tally.budget.get_or_insert_default();
        budget.yielded = Some(yielded);
        eprintln!(
            "ignite: the deferred checks at {master} {}",
            budget.summary()
        );
    }
}
