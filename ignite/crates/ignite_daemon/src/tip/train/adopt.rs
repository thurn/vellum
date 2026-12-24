//! Applies to a train the staging adaptation it owes for an earlier train's repair.
//!
//! A train completes 20 minutes after its promotion even if the adaptation of one of its repairs
//! is still open, and the next train then owes that adaptation. The hub offers the adaptation's
//! landing here as a repair once it is on `staging`. Nothing is gated before the push: the push
//! starts a new generation, and its verdicts decide whether the train ships. A patch that
//! conflicts with the train is reported once, and the hub files a repair ticket for it.

use ignite_core::ids::Commit;
use ignite_core::tipround::shared::train::{
    Action, Effect, Lease, Mutation, Operation, OwedState, Record, Response,
};
use ignite_core::traits::{Error, Rebase, Result};

use super::{Claim, candidate, claim, reference, remote, require_running, send};
use crate::server::Context;
use crate::steps;
use crate::tip::{TipOutcome, TipVerifier};

impl TipVerifier {
    /// Replays the adaptation that landed on `staging` as `receipt` onto the head of `record`'s
    /// train, and pushes it to the train's ref.
    pub(super) fn adopt(
        &self,
        ctx: &Context,
        claim: &Claim,
        record: &Record,
        response: &Response,
        receipt: &Commit,
    ) -> Result<TipOutcome> {
        let head = &record.pin.head;
        let landed = response
            .forward
            .as_ref()
            .filter(|repair| repair.work.commits.last() == Some(receipt))
            .ok_or_else(|| Error::Conflict("missing the adaptation's landing".into()))?;
        ctx.git.fetch_commit(receipt)?;
        let target = match ctx
            .git
            .replay_selected(&ctx.repo, head, &landed.work.commits)?
        {
            Rebase::Clean {
                onto, head: target, ..
            } if onto == *head => target,
            Rebase::Clean { .. } => {
                return Err(Error::Conflict("wrong train replay base".into()));
            }
            Rebase::Conflict { files } => {
                claim.with_lease(ctx, |lease| {
                    send(ctx, Action::AdoptConflict { lease, files })
                })?;
                return Ok(TipOutcome::Recovered);
            }
        };
        let commits = if target == *head {
            Vec::new()
        } else {
            self.work.candidate_history(ctx, head, &target)?
        };
        require_running()?;
        self.require_machine_on()?;
        candidate::require_current_policy(ctx)?;
        if remote(ctx)?.as_ref() != Some(head) {
            return Err(Error::Conflict(
                "the train ref moved before the adaptation".into(),
            ));
        }
        if !steps::refuse_stop("the adaptation push to the train has begun") {
            return Err(Error::Conflict("the adaptation was stopped".into()));
        }
        let critical = steps::critical();
        let result = claim.with_lease(ctx, |lease| {
            let mutation = Mutation {
                lease,
                operation: Operation::Repair(receipt.clone()),
                expected_ref: Some(head.clone()),
                target,
            };
            publish(ctx, mutation, commits)
        });
        drop(critical);
        steps::allow_stop();
        result
    }
}

fn publish(ctx: &Context, mutation: Mutation, commits: Vec<Commit>) -> Result<TipOutcome> {
    let (head, target) = (mutation.lease.pin.head.clone(), mutation.target.clone());
    let (_, grant) = send(ctx, Action::Adopt { mutation, commits })?;
    if target == head {
        return Ok(TipOutcome::Recovered);
    }
    // Recording the intent moved the train to repairing, which ended the lease of the claim.
    let lease = grant
        .lease
        .filter(|lease| lease.pin.head == head && lease.writer == ctx.machine)
        .ok_or_else(|| Error::Conflict("the hub granted no lease for the adaptation".into()))?;
    let effect = grant
        .effect
        .filter(|e| e.intent.target == target && e.finalized_at.is_none())
        .ok_or_else(|| Error::Conflict("the hub did not record this adaptation".into()))?;
    if grant.push_authorized {
        // The observation below decides whether the push arrived.
        let _ = ctx
            .git
            .push_expected(&ctx.repo, &target, reference(ctx)?, &head);
    }
    observe(ctx, lease, &effect)
}

fn observe(ctx: &Context, lease: Lease, effect: &Effect) -> Result<TipOutcome> {
    let (_, reply) = send(
        ctx,
        Action::Observed {
            lease,
            effect: effect.intent.id(),
            remote: remote(ctx)?,
        },
    )?;
    if reply.effect.is_some_and(|e| e.finalized_at.is_some()) {
        Ok(TipOutcome::Recovered)
    } else {
        Err(Error::Conflict(
            "the train ref does not contain the recorded adaptation".into(),
        ))
    }
}

/// Finishes an adaptation push that this machine recorded and did not make, because its process
/// ended in between. No worker holds the adaptation's ticket any more, so nobody else would. The
/// push names the same commit and requires the old head, so repeating it can move the ref only
/// once.
pub(super) fn resume(ctx: &Context, record: &Record, effect: &Effect) -> Result<()> {
    let intent = &effect.intent;
    let owed = effect.repair.as_ref().is_some_and(|repair| {
        record
            .owed
            .iter()
            .any(|owed| owed.state == OwedState::Open && owed.ticket == repair.ticket)
    });
    if !owed || intent.lease.writer != ctx.machine || intent.lease.expires_at > ctx.clock.now() {
        return Ok(());
    }
    let (lease, _) = claim(ctx, &record.pin, intent.operation.clone())?;
    let _ = ctx
        .git
        .push_expected(&ctx.repo, &intent.target, reference(ctx)?, &record.pin.head);
    observe(ctx, lease, effect).map(drop)
}
