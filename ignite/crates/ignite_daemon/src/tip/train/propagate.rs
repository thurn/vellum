//! Apply only the confirmed repair range. Staging can move while its gate
//! runs, so even a conflict or an empty replay needs a fresh tip check.
//!
//! The copy never delays a verdict on the repaired train. On December 23 train 32 took a repair
//! at 10:11 AM Pacific, and its only verifier gated two copies for `staging` until about 10:35 AM
//! before it verified the repaired head. Nothing in a copy changes what the train contains, so a
//! platform verifies the head first ([`copy_waits`]), and a copy's gate ends as soon as the train
//! needs the machine or `staging` leaves the commit the copy was built on ([`Watch`]). A machine
//! runs one round at a time, so a copy only uses cores that no round of the train wants. The hub
//! still promotes nothing until every repair's copy is settled.

use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::tipround::shared::train::{Action, Append, Lease, Mutation, Operation, Response};
use ignite_core::traits::{Error, Push, Rebase, Result};
use serde::{Deserialize, Serialize};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use super::{Claim, candidate, remote, require_running, send};
use crate::land::lease::try_acquire;
use crate::server::Context;
use crate::steps;
use crate::steps::Activity;
use crate::tip::{ListingPhase, TipOutcome, TipVerifier, touches};

/// How often the watcher of a copy's gate reads the `staging` tip from the remote.
const POLL: Duration = if cfg!(test) {
    Duration::from_millis(1)
} else {
    Duration::from_secs(20)
};

/// Every this many reads, the watcher asks the hub whether the train needs this machine.
const TRAIN_EVERY: u32 = if cfg!(test) { 1 } else { 3 };

/// Why the gate of a repair's copy ended before its result.
enum Ended {
    /// `staging` left the commit the copy was built on, so the copy can no longer be pushed.
    StagingMoved,
    /// The train at this head needs this machine, or moved on and took the copy's lease.
    TrainNeeds(Commit),
}

/// Whether the recovery the hub offers is the staging copy of a repair, with its push not yet
/// begun. An unfinished push must be observed first, because its outcome is unknown.
pub(super) fn copy_waits(response: &Response) -> bool {
    matches!(response.recovery, Some(Operation::Propagate(_))) && response.effect.is_none()
}

/// Consecutive rounds where `staging` moved or its lease was busy while gating the same repair
/// replay. Persisted in `tip_state` across separate round processes so repeated races hand off
/// to a `train-adaptation` ticket instead of livelocking the canonical verifier.
#[derive(Clone, Serialize, Deserialize)]
pub(in crate::tip) struct PropagateRaces {
    source: Commit,
    misses: u8,
}

/// After this many consecutive rounds losing the `staging` race while gating the same repair,
/// hand the replay off to a `train-adaptation` ticket (whose ordinary `ignite land` rebases
/// incrementally on a moving `staging` branch) so the train verifier is not starved.
const MAX_STAGING_RACES: u8 = 2;

struct Gated {
    target: Commit,
    displaced: Vec<CheckName>,
    passes: Vec<ResultKey>,
}

/// Why a repair could not be copied to staging. `conflicts` is what the adaptation's gate must
/// cover (see [`Action::ForwardFailed`]).
struct Refusal {
    reason: String,
    conflicts: Option<Vec<String>>,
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
            if self.propagate_races.take().is_some() {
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
            let base = ctx.git.tip(staging)?;
            if !ctx.git.is_ancestor(&record.cut, &base)?
                || remote(ctx)?.as_ref() != Some(&record.pin.head)
            {
                return Err(Error::Conflict(
                    "the staging or train history changed".into(),
                ));
            }
            let gated = match self.unless_ended(ctx, &claim, &base, || {
                self.gate_repair(ctx, repair, &base, &decision.evidence)
            }) {
                Ok(gated) => gated?,
                Err(Ended::StagingMoved) => {
                    return self.record_staging_race(ctx, &claim, source, base, true);
                }
                // The repair stays pending, and this does not count as a lost race.
                Err(Ended::TrainNeeds(by)) => return Ok(TipOutcome::Superseded { by }),
            };
            require_running()?;
            self.require_machine_on()?;
            if ctx.git.tip(staging)? != base {
                return self.record_staging_race(ctx, &claim, source, base, true);
            }
            let payload =
                serde_json::json!({"machine":ctx.machine, "ticket":repair.ticket, "source":source, "class":"train"});
            let Ok(held) = try_acquire(ctx, &holder, payload)? else {
                return self.record_staging_race(ctx, &claim, source, base, false);
            };
            if ctx.git.tip(staging)? != base {
                drop(held);
                return self.record_staging_race(ctx, &claim, source, base, true);
            }
            candidate::require_current_policy(ctx)?;
            if remote(ctx)?.as_ref() != Some(&record.pin.head) || !held.confirmed() {
                return Err(Error::Conflict(
                    "the staging lease or train head changed".into(),
                ));
            }
            let result = claim.with_lease(ctx, |lease| {
                finish_propagate(ctx, lease, operation, staging, base, gated)
            });
            if result.is_ok() && self.propagate_races.take().is_some() {
                self.save(ctx);
            }
            result
        })
    }

    /// Runs `gate` while a thread watches for a reason its result is of no use, and ends the
    /// gate's commands when there is one. Work that no activity runs cannot be stopped, so it
    /// runs unwatched. A stop that someone else asked for stays, and ends the round as usual.
    fn unless_ended<T>(
        &self,
        ctx: &Context,
        claim: &Claim,
        base: &Commit,
        gate: impl FnOnce() -> T,
    ) -> std::result::Result<T, Ended> {
        let Some(activity) = steps::current() else {
            return Ok(gate());
        };
        let found = Mutex::new(None);
        let (done, over) = mpsc::channel::<()>();
        let watch = Watch {
            verifier: self,
            ctx,
            claim,
            base,
            activity: &activity,
            found: &found,
        };
        let result = thread::scope(|threads| {
            threads.spawn(move || watch.run(&over));
            let result = gate();
            drop(done);
            result
        });
        match found.into_inner().unwrap_or_else(PoisonError::into_inner) {
            Some(ended) if activity.withdraw_own_stop() => Err(ended),
            _ => Ok(result),
        }
    }

    fn record_staging_race(
        &mut self,
        ctx: &Context,
        claim: &Claim,
        source: &Commit,
        base: Commit,
        staging_moved: bool,
    ) -> Result<TipOutcome> {
        let misses = self
            .propagate_races
            .take()
            .filter(|r| r.source == *source)
            .map_or(1, |r| r.misses.saturating_add(1));
        if misses < MAX_STAGING_RACES {
            self.propagate_races = Some(PropagateRaces {
                source: source.clone(),
                misses,
            });
            self.save(ctx);
            return Ok(TipOutcome::Recovered);
        }
        let reason = if staging_moved {
            format!(
                "Staging moved during {misses} consecutive gate runs while replaying this repair."
            )
        } else {
            format!(
                "The staging lease stayed busy across {misses} consecutive gate runs while \
                 replaying this repair."
            )
        };
        let result = claim.with_lease(ctx, |lease| {
            send(
                ctx,
                Action::ForwardFailed {
                    lease,
                    base: base.clone(),
                    target: None,
                    remote: base,
                    reason,
                    // The replay applied each time, so no file needs its checks again.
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
    ) -> Result<std::result::Result<Gated, Refusal>> {
        let start = &repair.target.pin.head;
        let target = match ctx
            .git
            .replay_range(&ctx.repo, base, start, &repair.work.commits)?
        {
            Rebase::Conflict { files } => {
                return Ok(Err(Refusal {
                    reason: format!("The patch conflicted in {}.", files.join(", ")),
                    conflicts: Some(files),
                }));
            }
            Rebase::Clean { onto, head, .. } if onto == *base => head,
            Rebase::Clean { .. } => {
                return Err(Error::Conflict("wrong staging replay base".into()));
            }
        };
        let Some(displaced) = self.work.staging_gate(ctx, &target)? else {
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

/// Watches the gate of one copy (see [`TipVerifier::unless_ended`]).
struct Watch<'a> {
    verifier: &'a TipVerifier,
    ctx: &'a Context,
    claim: &'a Claim,
    base: &'a Commit,
    activity: &'a Activity,
    found: &'a Mutex<Option<Ended>>,
}

impl Watch<'_> {
    fn run(&self, over: &Receiver<()>) {
        let mut reads: u32 = 0;
        while matches!(over.recv_timeout(POLL), Err(RecvTimeoutError::Timeout)) {
            if self.activity.stop_requested() {
                return;
            }
            reads += 1;
            let Some((ended, why)) = self.ended(reads.is_multiple_of(TRAIN_EVERY)) else {
                continue;
            };
            if self.activity.stop_itself() {
                *self.found.lock().unwrap_or_else(PoisonError::into_inner) = Some(ended);
                self.activity.set_step(&format!(
                    "ending the gate of a repair's staging copy: {why}"
                ));
            }
            return;
        }
    }

    /// A remote or hub that cannot answer proves nothing, so the gate goes on.
    fn ended(&self, ask_hub: bool) -> Option<(Ended, &'static str)> {
        let ctx = self.ctx;
        if self.claim.is_lost() {
            let head = remote(ctx).ok().flatten()?;
            return Some((Ended::TrainNeeds(head), "the train moved on"));
        }
        if ask_hub && let Some(head) = self.verifier.train_needs(ctx, false) {
            return Some((Ended::TrainNeeds(head), "the train needs this machine"));
        }
        let tip = ctx.git.tip(&ctx.config.repository.staging).ok()?;
        (tip != *self.base).then_some((Ended::StagingMoved, "staging moved"))
    }
}

fn finish_propagate(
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
