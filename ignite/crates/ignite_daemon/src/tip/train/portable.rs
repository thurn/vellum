//! The verifier's side of a train's portable batches (see
//! [`ignite_core::tipround::shared::train::portable`]).
//!
//! The canonical host that owns a portable family publishes the family's batches to the hub's
//! queue before its round runs them, in the round's run order, and then claims them through the
//! queue as it claims any train batch. Any canonical host or `[train] helpers` machine that has
//! nothing else to verify asks the hub for the first free batch, runs it at the train's head,
//! and reports it done. A batch whose checks already have a stored result is reported done
//! without running.
//!
//! A helper renews its lease on a timer while the batch runs, as the train's verify lease is
//! renewed (see [`super::lease`]). A renewal the hub refuses, because the lease lapsed and
//! another machine took the batch or a new generation revoked it, ends the timer, and the batch
//! is not reported done. Its results still count wherever their exact key is required.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError, mpsc};
use std::time::{Duration, Instant};

use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::tipround::shared::train::Action;
use ignite_core::tipround::shared::train::portable::{Batch, Grant};
use ignite_core::traits::{Error, Result};

use super::super::candidate::Selected;
use super::super::families::FamilyBatches;
use super::super::round::require_running;
use super::super::{TipCheck, TipOutcome, TipVerifier};
use super::send;
use crate::server::Context;

impl TipVerifier {
    /// The train's head when the hub has a portable batch for this host, which it has just
    /// leased to it, or has failures this host can search (see [`super::early`]). The round's
    /// own request resumes the lease. `None` when this host is not on the roster, there is
    /// neither, or the hub cannot say: an older hub rejects the request.
    pub(in crate::tip) fn portable_candidate(&self, ctx: &Context) -> Option<Selected> {
        if !ctx.config.train_helper(&self.host) || self.machine_is_off() || self.work.replay_waits()
        {
            return None;
        }
        match take(ctx, &self.host) {
            Ok(grant) => grant
                .map(|grant| grant.pin)
                .or_else(|| self.unsearched(ctx).map(|found| found.record.pin))
                .map(|pin| Selected {
                    commit: pin.head.clone(),
                    descendant: None,
                    pin: Some(pin),
                    recovery: None,
                    portable: true,
                    held: false,
                }),
            Err(error) => {
                eprintln!("ignite: no portable train batch: {error}");
                None
            }
        }
    }

    /// Runs the train's portable batches at the selected head, and searches its failures while
    /// no batch is free, until the hub has neither left for this host or hands out a batch of
    /// another generation.
    pub(in crate::tip) fn help_train(
        &mut self,
        ctx: &Context,
        selected: &Selected,
    ) -> Result<TipOutcome> {
        let pin = selected
            .pin
            .clone()
            .ok_or_else(|| Error::Invalid("a portable round needs a train pin".into()))?;
        ctx.git.fetch_commit(&pin.head)?;
        loop {
            require_running()?;
            self.require_machine_on()?;
            if self.work.replay_waits() {
                eprintln!(
                    "ignite: portable helper at {} gives its landing tree to a waiting replay",
                    pin.head
                );
                break;
            }
            let Some(grant) = take(ctx, &self.host)? else {
                if self.search_early(ctx, &pin)? {
                    continue;
                }
                break;
            };
            if grant.pin != pin {
                break;
            }
            crate::steps::step(format!(
                "running batch {} of {} for train {} generation {}",
                grant.batch.batch, grant.batch.family, pin.train.0, pin.generation
            ));
            let names: Vec<_> = unanswered(ctx, &grant.batch.checks)?
                .into_iter()
                .map(|key| key.check)
                .collect();
            let lease = Held::new(grant.clone());
            let mut yielded = false;
            if !names.is_empty() {
                yielded = lease.renewing(
                    ctx,
                    self.renew_every,
                    || self.work.replay_waits(),
                    || {
                        self.work.run_beside(ctx, &pin.head, &names, false);
                    },
                );
            }
            if yielded {
                eprintln!(
                    "ignite: portable helper at {} gave its landing tree to a waiting replay",
                    pin.head
                );
                break;
            }
            if lease.is_lost() {
                continue;
            }
            send(
                ctx,
                Action::PortableDone {
                    pin: pin.clone(),
                    family: grant.batch.family,
                    batch: grant.batch.batch,
                },
            )?;
        }
        Ok(TipOutcome::TrainChecked)
    }

    /// Publishes the portable families of `queue`, the families this round runs in its run
    /// order, to the hub's queue so that helpers can take their batches. Only the owner of a
    /// portable family, which holds the train's verify lease, lists it. A hub that cannot
    /// take the queue leaves the round to run every batch itself, as before helpers.
    pub(in crate::tip) fn publish_portable(
        &self,
        ctx: &Context,
        queue: &[FamilyBatches],
        to_run: &[&TipCheck],
    ) {
        let Some(attempt) = self.train.as_ref() else {
            return;
        };
        if !ctx.config.train_helper(&self.host) {
            return;
        }
        let keys: HashMap<_, _> = to_run
            .iter()
            .filter(|check| check.key.platform.is_none())
            .map(|check| (&check.check, &check.key))
            .collect();
        let mut batches = Vec::new();
        for (family, cut) in queue {
            for (batch, names) in cut {
                let checks: Vec<ResultKey> = names
                    .iter()
                    .filter_map(|name| keys.get(name).map(|key| (*key).clone()))
                    .collect();
                if checks.len() == names.len() && !checks.is_empty() {
                    batches.push(Batch {
                        family: family.clone(),
                        batch: *batch,
                        rank: u32::try_from(batches.len()).unwrap_or(u32::MAX),
                        checks,
                    });
                }
            }
        }
        if batches.is_empty() {
            return;
        }
        let published = attempt.claim.with_lease(ctx, |lease| {
            send(ctx, Action::PortableQueue { lease, batches })
        });
        if let Err(error) = published {
            eprintln!("ignite: the train's portable batches stay with this host: {error}");
        }
    }
}

/// Asks the hub for a portable batch of a family this host runs.
pub(super) fn take(ctx: &Context, host: &str) -> Result<Option<Grant>> {
    let families = ctx
        .config
        .machine(host)
        .and_then(|machine| machine.families.clone())
        .unwrap_or_default();
    let (_, response) = send(ctx, Action::PortableTake { families })?;
    Ok(response.portable.and_then(|reply| reply.granted))
}

/// The keys of `checks` that have no stored pass or failure. A failure stored by any machine is
/// run again by the owner before it holds the train, so a helper need not repeat it.
fn unanswered(ctx: &Context, checks: &[ResultKey]) -> Result<Vec<ResultKey>> {
    let hits = ctx.hub.lookup(checks)?;
    Ok(checks
        .iter()
        .zip(hits.into_iter().chain(std::iter::repeat(None)))
        .filter(|(_, hit)| {
            !hit.as_ref()
                .is_some_and(|hit| matches!(hit.outcome, Outcome::Pass | Outcome::Fail))
        })
        .map(|(key, _)| key.clone())
        .collect())
}

/// A helper's lease on one portable batch.
struct Held {
    grant: Mutex<Grant>,
    /// Why the hub no longer honors the lease, once that is certain.
    lost: OnceLock<String>,
}

impl Held {
    fn new(grant: Grant) -> Self {
        Self {
            grant: Mutex::new(grant),
            lost: OnceLock::new(),
        }
    }

    fn is_lost(&self) -> bool {
        self.lost.get().is_some()
    }

    /// Renews the lease every `every` while `run` works, and stops `run` early when
    /// `replay_waits` signals that a landing waits for a landing tree. Returns whether `run`
    /// yielded to a waiting replay.
    fn renewing(
        &self,
        ctx: &Context,
        every: Duration,
        replay_waits: impl Fn() -> bool + Sync,
        run: impl FnOnce(),
    ) -> bool {
        let activity = crate::steps::current();
        let yielded = AtomicBool::new(false);
        let own_stopped = AtomicBool::new(false);
        let nap = every.min(if cfg!(test) {
            Duration::from_millis(10)
        } else {
            Duration::from_secs(2)
        });
        std::thread::scope(|threads| {
            let (done, wait) = mpsc::channel::<()>();
            let (yielded, own_stopped, activity) = (&yielded, &own_stopped, &activity);
            let replay_waits = &replay_waits;
            threads.spawn(move || {
                let mut last = Instant::now();
                while let Err(mpsc::RecvTimeoutError::Timeout) = wait.recv_timeout(nap) {
                    if replay_waits() {
                        yielded.store(true, Ordering::SeqCst);
                        if let Some(activity) = activity.as_ref()
                            && activity.stop_itself()
                        {
                            own_stopped.store(true, Ordering::SeqCst);
                        }
                        break;
                    }
                    if last.elapsed() < every {
                        continue;
                    }
                    last = Instant::now();
                    if let Err(error) = self.renew(ctx) {
                        eprintln!("ignite: portable batch lease renewal failed: {error}");
                        if self.is_lost() {
                            break;
                        }
                    }
                }
            });
            run();
            drop(done);
        });
        if own_stopped.load(Ordering::SeqCst)
            && let Some(activity) = activity.as_ref()
        {
            activity.withdraw_own_stop();
        }
        yielded.load(Ordering::SeqCst)
    }

    fn renew(&self, ctx: &Context) -> Result<()> {
        let mut grant = self.grant.lock().unwrap_or_else(PoisonError::into_inner);
        let renewed = send(
            ctx,
            Action::PortableRenew {
                pin: grant.pin.clone(),
                family: grant.batch.family.clone(),
                batch: grant.batch.batch,
            },
        )
        .and_then(|(_, response)| {
            response
                .portable
                .and_then(|reply| reply.granted)
                .ok_or_else(|| Error::Conflict("the portable lease was not renewed".into()))
        });
        match renewed {
            Ok(new) => {
                *grant = new;
                Ok(())
            }
            Err(Error::Conflict(reason)) => Err(self.lose(&reason)),
            Err(error) if grant.expires_at <= ctx.clock.now() => {
                Err(self.lose(&format!("the portable lease expired. {error}")))
            }
            Err(error) => Err(error),
        }
    }

    fn lose(&self, reason: &str) -> Error {
        let reason = format!("the portable lease was lost: {reason}");
        let _ = self.lost.set(reason.clone());
        Error::Conflict(reason)
    }
}
