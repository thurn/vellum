//! Apply only the confirmed repair range. Staging can move while its gate
//! runs, so even a conflict or an empty replay needs a fresh tip check.
//!
//! The copy never delays a verdict on the repaired train. On December 23 train 32 took a repair
//! at 10:11 AM Pacific, and its only verifier gated two copies for `staging` until about 10:35 AM
//! before it verified the repaired head. Nothing in a copy changes what the train contains, so a
//! platform verifies the head first ([`staging_write_waits`]). A machine runs one round at a time, so a copy
//! only uses cores that no round of the train wants: once the train needs the machine, the copy
//! ends its gate, stops waiting for the `staging` lease, and gives the lease back if it holds it
//! ([`TipVerifier::train_takes`]). The hub still promotes nothing until every repair's copy is
//! settled.
//!
//! On December 23 train 33 waited more than an hour for a copy whose patch applied and whose gate
//! passed, because the copy asked for the `staging` lease once and landings held it nearly all the
//! time. A copy now waits for the lease ahead of the queued landings, and gates again while it
//! holds the lease if the tip moved (see `turn`). That gate runs only what the commits landed since
//! the gate before it can change (see [`CopyGates`]).
//!
//! A repair that conflicts with `staging` is often not needed there, because `staging` already has
//! another fix. On December 24 a worker closed such an adaptation of train 35 with nothing
//! changed. So the checks that the repair fixed run at the tip before a ticket is filed, and
//! before the copy asks for the lease (see `already`).

use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::tipround::shared::train::{Action, Append, Lease, Mutation, Operation, Response};
use ignite_core::traits::{Error, Push, Rebase, Result};
use serde::{Deserialize, Serialize};

use super::turn::{NoTurn, StagingTurn, Turn};
use super::{Claim, candidate, remote, require_running, send};
use crate::server::Context;
use crate::steps;
use crate::tip::{CopyGates, ListingPhase, TipOutcome, TipVerifier, touches};

/// How long the copy waits for the `staging` lease. A landing's turn lasts at most 4 minutes, and
/// a release train's own write holds it for at most 15.
const WAIT_S: f64 = 15.0 * 60.0;

/// Every this many reads, the watcher asks the hub whether the train needs this machine.
const TRAIN_EVERY: u32 = if cfg!(test) { 1 } else { 3 };

/// Whether the recovery the hub offers changes only `staging`, with its push not yet begun: the
/// copy of a repair, or the revert of a landing the train already undid. An unfinished push must
/// be observed first, because its outcome is unknown.
pub(super) fn staging_write_waits(response: &Response) -> bool {
    matches!(
        response.recovery,
        Some(Operation::Propagate(_) | Operation::RevertStaging(_))
    ) && response.effect.is_none()
}

/// How many rounds in a row the copy of one repair ran out of time: its pre-lease gate ran past
/// its budget, it waited for the `staging` lease for [`WAIT_S`], or its gate under the lease
/// outlasted its turn. Kept in `tip_state`, because each round is a separate process.
#[derive(Clone, Serialize, Deserialize)]
pub(in crate::tip) struct CopyOverruns {
    source: Commit,
    rounds: u8,
}

/// After this many rounds in a row that ran out of time, a `train-adaptation` ticket gets the
/// repair, so that the copy does not hold up every landing again and again.
const MAX_OVERRUNS: u8 = 2;

pub(super) struct Gated {
    pub(super) target: Commit,
    pub(super) displaced: Vec<CheckName>,
    pub(super) passes: Vec<ResultKey>,
}

/// Why a repair could not be copied to staging. `conflicts` is what the adaptation's gate must
/// cover (see [`Action::ForwardFailed`]).
pub(super) struct Refusal {
    pub(super) reason: String,
    pub(super) conflicts: Option<Vec<String>>,
}

impl From<String> for Refusal {
    fn from(reason: String) -> Self {
        Self {
            reason,
            conflicts: None,
        }
    }
}

impl From<&str> for Refusal {
    fn from(reason: &str) -> Self {
        reason.to_owned().into()
    }
}

impl TipVerifier {
    pub(super) fn propagate(
        &mut self,
        ctx: &Context,
        source: &Commit,
        lease: Lease,
        response: &Response,
    ) -> Result<TipOutcome> {
        let operation = Operation::Propagate(source.clone());
        if let Some(effect) = &response.effect {
            if effect.intent.operation != operation || effect.finalized_at.is_some() {
                return Err(Error::Conflict(
                    "another train write needs observation".into(),
                ));
            }
            let outcome = observe(ctx, lease, &effect.intent, None)?;
            if self.copy_overruns.take().is_some() {
                self.save(ctx);
            }
            return Ok(outcome);
        }
        let repair = response
            .forward
            .as_ref()
            .filter(|r| {
                r.work.commits.last() == Some(source) && r.target.pin.train == lease.pin.train
            })
            .ok_or_else(|| Error::Conflict("missing confirmed repair range".into()))?;
        let record = response
            .status
            .active
            .as_ref()
            .filter(|r| r.pin == lease.pin)
            .ok_or_else(|| Error::Conflict("the train changed before staging replay".into()))?;
        let decision = response
            .dispositions
            .iter()
            .find(|d| d.source == *source)
            .ok_or_else(|| Error::Conflict("missing staging obligation".into()))?;
        let staging = &ctx.config.repository.staging;
        let holder = format!("{}:propagate:{}", ctx.machine, lease.serial);
        let claim = Claim::new(lease, None);
        let renew_every = self.renew_every;
        claim.renewing(ctx, renew_every, || {
            ctx.git.fetch_commit(source)?;
            let require_history = |base: &Commit| {
                if !ctx.git.is_ancestor(&record.cut, base)?
                    || remote(ctx)?.as_ref() != Some(&record.pin.head)
                {
                    return Err(Error::Conflict(
                        "the staging or train history changed".into(),
                    ));
                }
                Ok(())
            };
            let turn = StagingTurn {
                ctx,
                what: "the gate of a repair's staging copy",
                unwanted: |asked: u32| self.train_takes(ctx, &claim, asked, |_| false),
            };
            let mut earlier = CopyGates::new(source);
            let mut gate = |base: &Commit| {
                require_history(base)?;
                self.gate_repair(ctx, repair, base, &decision.evidence, &mut earlier)
            };
            require_history(&ctx.git.tip(staging)?)?;
            if let Some(settled) = self.copy_conflict(ctx, &claim, repair, decision)? {
                return Ok(settled);
            }
            let ahead = match turn.ahead_until_short(&mut gate, std::result::Result::is_ok)? {
                Ok(ahead) => ahead,
                Err(NoTurn::Unwanted(by)) => return Ok(TipOutcome::Superseded { by }),
                Err(NoTurn::OutOfTime) => return self.record_overrun(ctx, &claim, source),
            };
            require_running()?;
            self.require_machine_on()?;
            let payload = serde_json::json!({
                "machine": ctx.machine, "ticket": repair.ticket, "source": source, "class": "train",
            });
            let taken = turn.take(ahead, &holder, &payload, WAIT_S, gate)?;
            let Turn { held, base, gated } = match taken {
                Ok(turn) => turn,
                // The repair stays pending, and this does not count as an overrun.
                Err(NoTurn::Unwanted(by)) => return Ok(TipOutcome::Superseded { by }),
                Err(NoTurn::OutOfTime) => return self.record_overrun(ctx, &claim, source),
            };
            require_running()?;
            self.require_machine_on()?;
            candidate::require_current_policy(ctx)?;
            if ctx.git.tip(staging)? != base
                || remote(ctx)?.as_ref() != Some(&record.pin.head)
                || !held.confirmed()
            {
                return Err(Error::Conflict(
                    "the staging tip, its lease or the train head changed".into(),
                ));
            }
            let result = claim.with_lease(ctx, |lease| {
                finish_propagate(ctx, lease, operation, staging, base, gated)
            });
            if result.is_ok() && self.copy_overruns.take().is_some() {
                self.save(ctx);
            }
            result
        })
    }

    /// Counts a round whose copy ran out of time, and hands the repair to a ticket after
    /// [`MAX_OVERRUNS`] of them.
    fn record_overrun(
        &mut self,
        ctx: &Context,
        claim: &Claim,
        source: &Commit,
    ) -> Result<TipOutcome> {
        let rounds = self
            .copy_overruns
            .take()
            .filter(|r| r.source == *source)
            .map_or(1, |r| r.rounds.saturating_add(1));
        if rounds < MAX_OVERRUNS {
            self.copy_overruns = Some(CopyOverruns {
                source: source.clone(),
                rounds,
            });
            self.save(ctx);
            return Ok(TipOutcome::Recovered);
        }
        let base = ctx.git.tip(&ctx.config.repository.staging)?;
        let reason = format!(
            "The copy ran out of time in {rounds} consecutive rounds, while it gated this repair \
             or waited for the staging lease."
        );
        let result = claim.with_lease(ctx, |lease| {
            send(
                ctx,
                Action::ForwardFailed {
                    lease,
                    base: base.clone(),
                    target: None,
                    remote: base,
                    reason,
                    // No replay conflicted, so no file needs its checks again.
                    conflicts: Some(Vec::new()),
                },
            )?;
            Ok(TipOutcome::Recovered)
        });
        if result.is_ok() {
            self.save(ctx);
        }
        result
    }

    fn gate_repair(
        &self,
        ctx: &Context,
        repair: &Append,
        base: &Commit,
        failures: &[ResultKey],
        earlier: &mut CopyGates,
    ) -> Result<std::result::Result<Gated, Refusal>> {
        let start = &repair.target.pin.head;
        let target = match ctx
            .git
            .replay_range(&ctx.repo, base, start, &repair.work.commits)?
        {
            Rebase::Conflict { files } => {
                return Ok(Err(Refusal {
                    reason: super::already::conflicted(&files),
                    conflicts: Some(files),
                }));
            }
            Rebase::Clean { onto, head, .. } if onto == *base => head,
            Rebase::Clean { .. } => {
                return Err(Error::Conflict("wrong staging replay base".into()));
            }
        };
        let changed = ctx.git.changed(base, &target)?;
        let Some(displaced) = self.work.copy_gate(ctx, &target, &changed, earlier)? else {
            return Ok(Err("The staging landing gate did not pass.".into()));
        };
        let mut passes = Vec::new();
        if target == *base {
            // An empty replay proves the net patch is present. The ordinary
            // gate sees no diff, so independently verify checks whose inputs
            // cover the original changed paths on this exact staging tree.
            let end = repair.work.commits.last().expect("confirmed range");
            let paths = ctx.git.changed(start, end)?;
            let listing = self.candidate_checks(ctx, base, ListingPhase::All)?;
            let mut names = Vec::new();
            // A broad build can cover every path and still miss the
            // regression. Require each original check at its new input hash.
            for failed in failures {
                let Some(check) = listing.checks.iter().find(|c| {
                    c.runnable && c.check == failed.check && c.key.platform == failed.platform
                }) else {
                    return Ok(Err(format!(
                        "The original check {} could not run on staging.",
                        failed.check
                    )
                    .into()));
                };
                if !names.contains(&check.check) {
                    names.push(check.check.clone());
                    passes.push(check.key.clone());
                }
            }
            for path in &paths {
                let Some(check) = listing
                    .checks
                    .iter()
                    .find(|c| c.runnable && touches(std::slice::from_ref(path), &c.inputs))
                else {
                    return Ok(Err(format!("No runnable check covered {path}.").into()));
                };
                if !names.contains(&check.check) {
                    names.push(check.check.clone());
                    passes.push(check.key.clone());
                }
            }
            if names.is_empty() {
                return Ok(Err("No check covered the empty replay.".into()));
            }
            let runs = self.try_probe(ctx, base, &names, true)?;
            if !passes.iter().all(|key| {
                runs.iter().any(|r| {
                    r.check == key.check
                        && r.outcome == Outcome::Pass
                        && r.input_hash.as_ref() == Some(&key.hash)
                })
            }) {
                return Ok(Err(
                    "The covering checks did not prove an equivalent repair.".into(),
                ));
            }
        }
        Ok(Ok(Gated {
            target,
            displaced,
            passes,
        }))
    }
}

impl TipVerifier {
    /// The head of the train at which this machine is needed, or to which the train moved when it
    /// took the train lease of a write to `staging`. The train also needs the machine for a
    /// recovery that `recovery` accepts. A watcher that has asked `asked` times calls it, and the
    /// hub is polled every [`TRAIN_EVERY`] of them. A remote or hub that cannot answer proves
    /// nothing, so the write goes on.
    pub(super) fn train_takes(
        &self,
        ctx: &Context,
        claim: &Claim,
        asked: u32,
        recovery: impl Fn(&Operation) -> bool,
    ) -> Option<(Commit, &'static str)> {
        if claim.is_lost() {
            let head = remote(ctx).ok().flatten()?;
            return Some((head, "the train moved on"));
        }
        if !asked.is_multiple_of(TRAIN_EVERY) {
            return None;
        }
        let head = self.train_needs(ctx, recovery)?;
        Some((head, "the train needs this machine"))
    }
}

pub(super) fn finish_propagate(
    ctx: &Context,
    lease: Lease,
    operation: Operation,
    staging: &str,
    base: Commit,
    gated: std::result::Result<Gated, Refusal>,
) -> Result<TipOutcome> {
    let gated = match gated {
        Ok(gated) => gated,
        Err(Refusal { reason, conflicts }) => {
            send(
                ctx,
                Action::ForwardFailed {
                    lease,
                    base: base.clone(),
                    target: None,
                    remote: base,
                    reason,
                    conflicts,
                },
            )?;
            return Ok(TipOutcome::Recovered);
        }
    };
    let mutation = Mutation {
        lease,
        operation,
        expected_ref: Some(base),
        target: gated.target,
    };
    if !steps::refuse_stop(&format!("the repair push to {staging} has begun")) {
        return Err(Error::Conflict("the staging replay was stopped".into()));
    }
    let _critical = steps::critical();
    let result = publish(ctx, &mutation, gated.passes, gated.displaced);
    steps::allow_stop();
    result
}

fn publish(
    ctx: &Context,
    mutation: &Mutation,
    passes: Vec<ResultKey>,
    displaced_catches: Vec<CheckName>,
) -> Result<TipOutcome> {
    let base = mutation.expected_ref.as_ref().expect("staging tip");
    let (_, grant) = send(
        ctx,
        Action::Forward {
            mutation: mutation.clone(),
            passes,
            displaced_catches,
        },
    )?;
    if *base == mutation.target {
        return Ok(TipOutcome::Recovered);
    }
    let intent = grant
        .effect
        .filter(|e| e.intent == *mutation && e.finalized_at.is_none())
        .ok_or_else(|| Error::Conflict("the hub did not record this staging replay".into()))?
        .intent;
    let mut refused = None;
    if grant.push_authorized {
        match ctx.git.push_expected(
            &ctx.repo,
            &intent.target,
            &ctx.config.repository.staging,
            base,
        ) {
            Ok(Push::Rejected { reason }) | Err(Error::Conflict(reason)) => refused = Some(reason),
            Ok(Push::Pushed { .. }) | Err(_) => {}
        }
    }
    observe(ctx, mutation.lease.clone(), &intent, refused)
}

fn observe(
    ctx: &Context,
    lease: Lease,
    intent: &Mutation,
    refused: Option<String>,
) -> Result<TipOutcome> {
    let head = ctx.git.tip(&ctx.config.repository.staging)?;
    let base = intent.expected_ref.as_ref().expect("staging tip");
    if head == intent.target || (head != *base && ctx.git.is_ancestor(&intent.target, &head)?) {
        send(
            ctx,
            Action::Observed {
                lease,
                effect: intent.id(),
                remote: Some(intent.target.clone()),
            },
        )?;
    } else if head != *base || refused.is_some() {
        send(
            ctx,
            Action::ForwardFailed {
                lease,
                base: base.clone(),
                target: Some(intent.target.clone()),
                remote: head,
                conflicts: refused.is_none().then(Vec::new),
                reason: refused.unwrap_or_else(|| "Staging advanced before the push.".into()),
            },
        )?;
    } else {
        // The request may still reach the remote. No new intent is safe
        // until the expected tip changes or the write is confirmed.
        return Err(Error::Conflict(
            "the staging push still needs a remote observation".into(),
        ));
    }
    Ok(TipOutcome::Recovered)
}
