//! How a release train's writer gates a change for `staging` that landings keep moving.
//!
//! The gate first runs without the `staging` lease, so landings go on meanwhile. The writer then
//! waits for the lease ahead of every queued landing. If the tip moved, it gates again while it
//! holds the lease, so no landing can move the tip a second time. The join of a shipped train
//! (`delivery`) and the staging copy of a repair (`propagate`) both work this way.
//!
//! The first gate of a join ends as soon as `staging` moves. A copy's does not. Until December 24
//! it did, and because `staging` moves every few minutes, it proved nothing and the gate under the
//! lease was a whole one. That morning three such gates of train 35's repairs held up every
//! landing for 15 minutes each. A copy's gate now ends by itself, and the next one judges again
//! only what landed since. While that is still long, the copy gates again without the lease
//! ([`StagingTurn::ahead_until_short`]).

use ignite_core::ids::Commit;
use ignite_core::traits::Result;

use super::require_running;
use super::watch::unless_ended;
use crate::land::lease::{HeldLease, acquire_ahead};
use crate::server::Context;

/// How long a writer may hold the `staging` lease through its gate. Every landing waits for it,
/// so it must end even when the gate does not. The checks that finished are cached for the next
/// round, so a writer that ran out of time has less to do then.
const HOLD_S: f64 = 15.0 * 60.0;

/// How long a copy may spend gating before it asks for the `staging` lease. Without this bound,
/// a slow pre-lease gate on an overloaded host or under a full-coverage fallback keeps renewing
/// the train lease indefinitely and never hands off to another host or an adaptation ticket.
const AHEAD_S: f64 = 20.0 * 60.0;

/// A copy takes the lease after a gate that passed in at most this many seconds, because the gate that follows
/// has about as much to do. A landing's turn lasts no longer.
const SHORT_GATE_S: f64 = 4.0 * 60.0;

/// A copy takes the lease after this many gates without it, however long the last one took, so
/// that a busy `staging` cannot keep it from landing.
const MAX_GATES_AHEAD: u32 = 3;

/// A change for `staging` and why its writer would stop working on it.
pub(super) struct StagingTurn<'a, W> {
    pub(super) ctx: &'a Context,
    /// What is gated, as a round's step names it.
    pub(super) what: &'static str,
    /// Asked with how many times it was asked before, throughout both gates and the wait. It
    /// gives the reason that the writer must stop and give the lease back.
    pub(super) unwanted: W,
}

/// How a gate that ran without the lease ended.
pub(super) struct Ahead<T> {
    base: Commit,
    /// `None` when `staging` left `base` during the gate.
    gated: Option<T>,
}

/// The gate's result for `base`, the tip of `staging` when the lease was `held`.
pub(super) struct Turn<T> {
    pub(super) held: HeldLease,
    pub(super) base: Commit,
    pub(super) gated: T,
}

/// Why a writer has no result it can push. It holds no lease and waits for none.
pub(super) enum NoTurn<E> {
    /// The lease did not come free in time, or the gate took longer than [`HOLD_S`].
    OutOfTime,
    Unwanted(E),
}

enum Ended<E> {
    Moved,
    OutOfTime,
    Unwanted(E),
}

type Outcome<T, E> = Result<std::result::Result<T, NoTurn<E>>>;

impl<E, W> StagingTurn<'_, W>
where
    E: Send,
    W: Fn(u32) -> Option<(E, &'static str)> + Sync,
{
    /// Runs `gate` on the present tip without the lease. An error at a tip that has since moved
    /// may come from the move, so the gate that follows in [`Self::take`] answers instead.
    pub(super) fn ahead<T>(&self, gate: impl FnOnce(&Commit) -> Result<T>) -> Outcome<Ahead<T>, E> {
        let staging = &self.ctx.config.repository.staging;
        let base = self.ctx.git.tip(staging)?;
        let gated = unless_ended(
            self.what,
            |asked| {
                self.unwanted(asked).or_else(|| {
                    // A remote that cannot answer proves nothing, so the gate goes on.
                    let moved = self.ctx.git.tip(staging).is_ok_and(|tip| tip != base);
                    moved.then_some((Ended::Moved, "staging moved"))
                })
            },
            || gate(&base),
        );
        let gated = match gated {
            Ok(Ok(gated)) => Some(gated),
            Ok(Err(error)) => {
                require_running()?;
                if self.ctx.git.tip(staging)? == base {
                    return Err(error);
                }
                None
            }
            Err(Ended::Unwanted(reason)) => return Ok(Err(NoTurn::Unwanted(reason))),
            Err(Ended::Moved | Ended::OutOfTime) => None,
        };
        Ok(Ok(Ahead { base, gated }))
    }

    /// Runs `gate` without the lease until `staging` stands still through a gate, or until a gate
    /// was short enough that the one under the lease will be too (see [`SHORT_GATE_S`]). `gate`
    /// must start from what its last run proved, or each run is as long as the first. An error at
    /// a tip that has since moved counts as a gate that must run again. A short gate counts only
    /// if `passed` accepts it: one that failed quickly leaves the next one everything to do.
    pub(super) fn ahead_until_short<T>(
        &self,
        mut gate: impl FnMut(&Commit) -> Result<T>,
        passed: impl Fn(&T) -> bool,
    ) -> Outcome<Ahead<T>, E> {
        let staging = &self.ctx.config.repository.staging;
        let mut base = self.ctx.git.tip(staging)?;
        let mut ran = 0;
        let started = self.ctx.clock.now();
        loop {
            let began = self.ctx.clock.now();
            let gated = match unless_ended(
                self.what,
                |asked| {
                    if self.ctx.clock.now().seconds_since(started) >= AHEAD_S {
                        return Some((Ended::OutOfTime, "its pre-lease gate ran out of time"));
                    }
                    self.unwanted(asked)
                },
                || gate(&base),
            ) {
                Ok(gated) => gated,
                Err(ended) => return Ok(Err(ended.into())),
            };
            require_running()?;
            ran += 1;
            let tip = self.ctx.git.tip(staging)?;
            if tip == base {
                let gated = Some(gated?);
                return Ok(Ok(Ahead { base, gated }));
            }
            let now = self.ctx.clock.now();
            let seconds = now.seconds_since(began);
            let short = seconds <= SHORT_GATE_S && gated.as_ref().is_ok_and(&passed);
            if short || ran >= MAX_GATES_AHEAD {
                return Ok(Ok(Ahead { base, gated: None }));
            }
            if now.seconds_since(started) >= AHEAD_S {
                return Ok(Err(NoTurn::OutOfTime));
            }
            base = tip;
        }
    }

    /// Waits at most `wait_s` seconds for the lease, and runs `gate` again while holding it if
    /// the tip is no longer the one `ahead` was gated on.
    pub(super) fn take<T>(
        &self,
        ahead: Ahead<T>,
        holder: &str,
        payload: &serde_json::Value,
        wait_s: f64,
        gate: impl FnOnce(&Commit) -> Result<T>,
    ) -> Outcome<Turn<T>, E> {
        require_running()?;
        let ctx = self.ctx;
        // Ending the wait takes the writer out of the queue. A lease that came at the same
        // moment is dropped, which releases it.
        let held = match unless_ended(
            self.what,
            |asked| self.unwanted(asked),
            || acquire_ahead(ctx, holder, payload, wait_s),
        ) {
            Ok(Ok(Some(held))) => held,
            Ok(Ok(None)) => return Ok(Err(NoTurn::OutOfTime)),
            Ok(Err(error)) => return Err(error),
            Err(ended) => return Ok(Err(ended.into())),
        };
        let tip = ctx.git.tip(&ctx.config.repository.staging)?;
        if let Some(gated) = ahead.gated.filter(|_| tip == ahead.base) {
            return Ok(Ok(Turn {
                held,
                base: tip,
                gated,
            }));
        }
        let began = ctx.clock.now();
        let gated = unless_ended(
            self.what,
            |asked| {
                if ctx.clock.now().seconds_since(began) >= HOLD_S {
                    return Some((Ended::OutOfTime, "its turn is over"));
                }
                self.unwanted(asked)
            },
            || gate(&tip),
        );
        Ok(match gated {
            Ok(gated) => Ok(Turn {
                held,
                base: tip,
                gated: gated?,
            }),
            Err(ended) => Err(ended.into()),
        })
    }

    fn unwanted(&self, asked: u32) -> Option<(Ended<E>, &'static str)> {
        (self.unwanted)(asked).map(|(reason, why)| (Ended::Unwanted(reason), why))
    }
}

impl<E> From<Ended<E>> for NoTurn<E> {
    fn from(ended: Ended<E>) -> Self {
        match ended {
            Ended::Unwanted(reason) => Self::Unwanted(reason),
            Ended::Moved | Ended::OutOfTime => Self::OutOfTime,
        }
    }
}
