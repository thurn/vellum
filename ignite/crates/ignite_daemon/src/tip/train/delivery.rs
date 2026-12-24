//! Promotion and reconciliation are separate operations. A verifier that
//! inherits an intent can only observe its ref, even after the lease expires.
//!
//! The join of `staging` with the shipped `master` is gated on the exact `staging` tip. On
//! 2026-12-23 train 32 shipped at 11:27 AM Pacific and could join from 11:45, but landings moved
//! `staging` about every 3 minutes, each holding its lease through a recheck. The join asked for
//! the lease once, after its gate, and began again whenever it was busy or `staging` had moved.
//! Now it ends a gate as soon as `staging` moves, then waits for the lease at the head of the
//! queue, and gates again while holding it if it must ([`TipVerifier::join`]).

use ignite_core::ids::Commit;
use ignite_core::protocol::hub::{TipState, TipVerified};
use ignite_core::protocol::promotion::VerifiedPrefix;
use ignite_core::tipround::shared::train::{
    Action, BranchDisposition, Lease, Mutation, Operation, Phase, Record, Response, sealed,
};
use ignite_core::traits::{Error, Push, Result};

use super::watch::unless_ended;
use super::{Claim, candidate, remote, require_running, send};
use crate::land::lease::{HeldLease, acquire_ahead};
use crate::server::Context;
use crate::steps;
use crate::tip::{TipOutcome, TipVerifier, work};

/// How long the join may hold the `staging` lease through its gate. Every landing waits for it,
/// so it must end even when the gate does not. The checks that finished are cached for the next
/// round, so a join that ran out of time has less to do then.
const JOIN_TURN_S: f64 = 15.0 * 60.0;

/// How long the join waits for the `staging` lease. A landing's turn lasts at most 4 minutes, and
/// a release train's own write at most [`JOIN_TURN_S`].
const JOIN_WAIT_S: f64 = 20.0 * 60.0;

/// The merge to push, or why `staging` cannot be joined.
type Prepared = std::result::Result<Commit, String>;

const fn waiting() -> TipOutcome {
    TipOutcome::Waiting {
        checks: vec![],
        unrunnable: vec![],
    }
}

impl TipVerifier {
    pub(super) fn deliver(
        &self,
        ctx: &Context,
        operation: &Operation,
        lease: Lease,
        response: &Response,
    ) -> Result<TipOutcome> {
        let pin = &lease.pin;
        let record = response
            .status
            .active
            .as_ref()
            .filter(|r| r.pin == *pin)
            .ok_or_else(|| Error::Conflict("the train generation changed".into()))?;
        if let Some(entry) = &response.effect
            && (entry.intent.operation != *operation
                || entry.intent.lease.pin != *pin
                || entry.finalized_at.is_some())
        {
            return Err(Error::Conflict(
                "another train write needs observation".into(),
            ));
        }
        let claim = Claim::new(lease, None);
        claim.renewing(ctx, self.renew_every, || {
            ctx.git.fetch_commit(&record.pin.head)?;
            let history =
                self.work
                    .candidate_history(ctx, &record.expected_master, &record.pin.head)?;
            work::check_cut(ctx, response, &record.expected_master, &history)?;
            let tail = history
                .iter()
                .position(|c| *c == record.cut)
                .map(|i| &history[i + 1..]);
            if tail != Some(response.train_commits.as_slice())
                || history.last() != Some(&record.pin.head)
                || !ctx.git.is_ancestor(&record.cut, &record.pin.head)?
            {
                return Err(Error::Conflict(
                    "the train has changes outside its recorded history".into(),
                ));
            }
            match (operation, record.phase) {
                (Operation::Promote, Phase::Promoting) => {
                    self.promote(ctx, &claim, record, response, &history)
                }
                (Operation::Reconcile, Phase::Reconciling) => {
                    self.join(ctx, &claim, record, response)
                }
                _ => Err(Error::Conflict("the train phase changed".into())),
            }
        })
    }

    fn promote(
        &self,
        ctx: &Context,
        claim: &Claim,
        record: &Record,
        response: &Response,
        history: &[Commit],
    ) -> Result<TipOutcome> {
        let pin = &record.pin;
        // The hub names the platforms that seal this train. An older hub names none,
        // which meant every canonical host.
        let hosts = if response.verifiers.is_empty() {
            ctx.config.candidate_hosts().into_keys().collect()
        } else {
            response.verifiers.clone()
        };
        if !response
            .policy_hash
            .as_ref()
            .is_some_and(|hash| sealed(pin, hash, hosts.into_iter(), &response.evidence))
        {
            return Err(Error::Conflict(
                "the train lacks exact canonical passes".into(),
            ));
        }
        let mut promoted = Self::classify(ctx, &record.expected_master, &pin.head, history);
        for entry in &mut promoted {
            if Some(&entry.commit) == response.joined.as_ref() {
                entry.product = Some(false);
            }
        }
        let branch = &ctx.config.repository.master;
        let target = &pin.head;
        let base = &record.expected_master;
        if response.effect.is_none() {
            self.before_write(ctx, record)?;
            if ctx.git.tip(branch)? != *base || !ctx.git.is_ancestor(base, target)? {
                return Err(Error::Conflict(
                    "master left the train's expected base".into(),
                ));
            }
            claim.with_lease(ctx, |lease| {
                publish(
                    ctx,
                    branch,
                    &Mutation {
                        lease,
                        operation: Operation::Promote,
                        expected_ref: Some(base.clone()),
                        target: target.clone(),
                    },
                )
            })?;
        }
        if ctx.git.tip(branch)? != *target {
            return Err(Error::Conflict(
                "master has not confirmed the exact promotion".into(),
            ));
        }
        claim.with_lease(ctx, |lease| {
            ctx.hub.tip_promoted(&VerifiedPrefix {
                train: Some(Mutation {
                    lease,
                    operation: Operation::Promote,
                    expected_ref: Some(base.clone()),
                    target: target.clone(),
                }),
                promoted: Some(promoted),
                waiver_confirmation: None,
                verified: TipVerified {
                    commit: target.clone(),
                    machine: ctx.machine.clone(),
                    state: TipState::Verified,
                    regression_passes: Some(
                        response
                            .evidence
                            .iter()
                            .flat_map(|e| e.passed.iter().cloned())
                            .collect(),
                    ),
                    regression_absences: None,
                    regression_listed: None,
                    failure: None,
                    failed_descendant: None,
                },
            })
        })?;
        Ok(TipOutcome::Verified)
    }

    fn before_write(&self, ctx: &Context, record: &Record) -> Result<()> {
        require_running()?;
        self.require_machine_on()?;
        candidate::require_current_policy(ctx)?;
        if remote(ctx)?.as_ref() != Some(&record.pin.head) {
            return Err(Error::Conflict("the private train ref changed".into()));
        }
        Ok(())
    }

    fn join(
        &self,
        ctx: &Context,
        claim: &Claim,
        record: &Record,
        response: &Response,
    ) -> Result<TipOutcome> {
        let shipped = &record.pin.head;
        let repo = &ctx.config.repository;
        if ctx.git.tip(&repo.master)? != *shipped {
            return Err(Error::Conflict("master moved after shipment".into()));
        }
        if let Some(entry) = &response.effect {
            return claim.with_lease(ctx, |lease| self.observe_join(ctx, lease, &entry.intent));
        }
        let base = ctx.git.tip(&repo.staging)?;
        let gated = unless_ended(
            "the join of staging with the shipped release",
            |_| {
                let moved = ctx.git.tip(&repo.staging).is_ok_and(|tip| tip != base);
                (claim.is_lost() || moved).then_some(((), "staging or the train moved"))
            },
            || self.prepare_join(ctx, record, &base, response),
        );
        require_running()?;
        let holder = claim.with_lease(ctx, |lease| {
            Ok(format!("{}:reconcile:{}", ctx.machine, lease.serial))
        })?;
        let payload = serde_json::json!({"machine":ctx.machine, "commit":shipped,"class":"train"});
        let Some(held) = acquire_ahead(ctx, &holder, &payload, JOIN_WAIT_S)? else {
            return Ok(waiting());
        };
        let tip = ctx.git.tip(&repo.staging)?;
        let (base, prepared) = match gated {
            Ok(prepared) if tip == base => (base, prepared?),
            _ => match self.prepare_join_in_turn(ctx, claim, record, &tip, response)? {
                Some(prepared) => (tip, prepared),
                None => return Ok(waiting()),
            },
        };
        self.push_join(ctx, claim, record, &held, base, prepared)
    }

    /// [`Self::prepare_join`] while this round holds the `staging` lease, so no landing can move
    /// the tip. `None` when it took longer than [`JOIN_TURN_S`] or the train lease was lost.
    fn prepare_join_in_turn(
        &self,
        ctx: &Context,
        claim: &Claim,
        record: &Record,
        base: &Commit,
        response: &Response,
    ) -> Result<Option<Prepared>> {
        let began = ctx.clock.now();
        unless_ended(
            "the join of staging with the shipped release",
            |_| {
                let over = ctx.clock.now().seconds_since(began) >= JOIN_TURN_S;
                (claim.is_lost() || over).then_some(((), "its turn is over"))
            },
            || self.prepare_join(ctx, record, base, response),
        )
        .map_or(Ok(None), |prepared| prepared.map(Some))
    }

    fn push_join(
        &self,
        ctx: &Context,
        claim: &Claim,
        record: &Record,
        held: &HeldLease,
        base: Commit,
        prepared: Prepared,
    ) -> Result<TipOutcome> {
        let shipped = &record.pin.head;
        let repo = &ctx.config.repository;
        if ctx.git.tip(&repo.staging)? != base {
            return Ok(TipOutcome::Recovered);
        }
        self.before_write(ctx, record)?;
        if ctx.git.tip(&repo.master)? != *shipped || !held.confirmed() {
            return Err(Error::Conflict(
                "the master head or staging lease changed".into(),
            ));
        }
        claim.with_lease(ctx, |lease| {
            let target = match prepared {
                Ok(target) => target,
                Err(reason) => {
                    send(
                        ctx,
                        Action::JoinBlocked {
                            lease,
                            staging: base,
                            reason,
                        },
                    )?;
                    return Ok(waiting());
                }
            };
            let mutation = Mutation {
                lease: lease.clone(),
                operation: Operation::Reconcile,
                expected_ref: Some(base),
                target,
            };
            publish(ctx, &repo.staging, &mutation)?;
            self.observe_join(ctx, lease, &mutation)
        })
    }

    /// Every release patch already has a gated staging copy, an equivalent
    /// or an explicit decision to differ. Replaying it here could reverse a
    /// newer edit or remove work deliberately retained for an in-place fix.
    fn prepare_join(
        &self,
        ctx: &Context,
        record: &Record,
        base: &Commit,
        response: &Response,
    ) -> Result<Prepared> {
        let shipped = &record.pin.head;
        if !ctx.git.is_ancestor(&record.cut, base)? {
            return Err(Error::Conflict("staging lost the released cut".into()));
        }
        for decision in &response.dispositions {
            match &decision.staging {
                BranchDisposition::Applied(copy)
                | BranchDisposition::Equivalent(copy)
                | BranchDisposition::Removed(copy) => {
                    if !ctx.git.is_ancestor(copy, base)? {
                        return Ok(Err(format!(
                            "Staging lost the recorded change {copy} for {}.",
                            decision.source
                        )));
                    }
                }
                BranchDisposition::Retained | BranchDisposition::IntentionalDifference(_) => {}
                _ => {
                    return Err(Error::Conflict(
                        "a staging disposition is unresolved".into(),
                    ));
                }
            }
        }
        if ctx.git.is_ancestor(shipped, base)? {
            return Ok(Ok(base.clone()));
        }
        let merge = match ctx.git.reconcile(
            &ctx.repo,
            base,
            shipped,
            base,
            "chore: reconcile the shipped release with staging",
        ) {
            Ok(merge) => merge,
            Err(Error::Conflict(reason)) => return Ok(Err(reason)),
            Err(error) => return Err(error),
        };
        if !self
            .work
            .staging_gate(ctx, &merge)?
            .is_some_and(|displaced| displaced.is_empty())
        {
            return Ok(Err(format!(
                "The gate did not fully verify the reconciliation at {merge}."
            )));
        }
        Ok(Ok(merge))
    }

    fn observe_join(&self, ctx: &Context, lease: Lease, intent: &Mutation) -> Result<TipOutcome> {
        let staging = ctx.git.tip(&ctx.config.repository.staging)?;
        let base = intent.expected_ref.as_ref().expect("recorded staging base");
        // A sibling verifier may lack the unpublished merge object. Walk
        // the observed ref, which also distinguishes a second-parent copy.
        let observed = if staging == intent.target {
            intent.target.clone()
        } else if staging == *base || !ctx.git.is_ancestor(base, &staging)? {
            return Err(Error::Conflict(
                "the staging push still needs a remote observation".into(),
            ));
        } else if base == &intent.target
            || self
                .work
                .candidate_history(ctx, base, &staging)?
                .contains(&intent.target)
        {
            intent.target.clone()
        } else {
            staging
        };
        send(
            ctx,
            Action::Observed {
                lease,
                effect: intent.id(),
                remote: Some(observed),
            },
        )?;
        Ok(TipOutcome::Recovered)
    }
}

/// Only the response to a newly persisted intent can authorize a push.
/// A lost reply from Git is settled by the caller's subsequent remote read.
fn publish(ctx: &Context, branch: &str, mutation: &Mutation) -> Result<()> {
    let base = mutation.expected_ref.as_ref().expect("published base");
    if !steps::refuse_stop(&format!("the train update to {branch} has begun")) {
        return Err(Error::Conflict("publication stopped".into()));
    }
    let _critical = steps::critical();
    let result = send(ctx, Action::Intent(mutation.clone())).and_then(|(_, grant)| {
        if grant
            .effect
            .is_none_or(|e| e.intent != *mutation || e.finalized_at.is_some())
        {
            return Err(Error::Conflict(
                "the hub did not confirm this train update".into(),
            ));
        }
        if grant.push_authorized && *base != mutation.target {
            match ctx
                .git
                .push_expected(&ctx.repo, &mutation.target, branch, base)
            {
                Ok(Push::Pushed { .. }) => {}
                Ok(Push::Rejected { reason }) => {
                    eprintln!("ignite: {branch} rejected the train update: {reason}");
                }
                Err(error) => eprintln!("ignite: checking {branch} after a push error: {error}"),
            }
        }
        Ok(())
    });
    steps::allow_stop();
    result
}
