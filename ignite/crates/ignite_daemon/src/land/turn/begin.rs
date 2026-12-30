//! How a pass begins, and how it takes the lease for a landing's turn.

use ignite_core::ids::TicketId;
use ignite_core::protocol::leases::TURN_LIMIT_S;
use ignite_core::traits::Result;

use super::super::lease::{HeldLease, Want};
use super::super::timeline::Timeline;
use super::super::turn_cores;
use super::{Asks, LONG_FIRST_S, LONG_RECHECK_S, LOST_PASSES, Landing, Limit, Turn, Turns};
use crate::server::Context;

impl Turns {
    /// How the landing asks for a turn it is due now. With fewer than [`LOST_PASSES`] lost
    /// passes it does not wait for the lease, unless its first pass was a long one that settled
    /// what it could ([`LONG_FIRST_S`]).
    fn asks(&self) -> Asks {
        if self.since_turn < LOST_PASSES && !self.fits() && self.first_pass_s <= LONG_FIRST_S {
            Asks::IfFree
        } else {
            Asks::Queues
        }
    }
}

impl Landing {
    /// Begins a pass of the push loop. A landing that has lost enough passes since it began, or
    /// since its last turn (see [`Turns::lost_passes`]), first takes the lease for its turn,
    /// which `timeline` notes. After a short recheck it already has the lease if it took it for
    /// the lost pass's push ([`Turns::keep_lease`]). Otherwise, with fewer than [`LOST_PASSES`]
    /// lost passes, it takes its turn only if the lease is free.
    /// When `limit` says that this pass may not be a turn, the next one that may be is. So it is
    /// when the landing gave its tree up while it waited for the lease. When a protected landing
    /// held up the last pass ([`Turns::lost_to_protected`]), this one takes a turn it is due only
    /// after its own wait for that landing ([`Turns::deferred`]).
    pub(in crate::land) fn begin_pass(
        &self,
        ctx: &Context,
        holder: &str,
        ticket: &TicketId,
        turns: &mut Turns,
        timeline: &mut Timeline,
        limit: Limit,
    ) -> Result<()> {
        turns.end();
        turns.deferred = None;
        let rechecks_first = turns.kept.begins_recheck();
        let kept = turns.kept_lease.take();
        if turns.began.is_some() {
            self.remember_lost_passes(ctx, ticket, turns);
        }
        if turns.passes == 1
            && let Some(began) = turns.landing_began
        {
            turns.first_pass_s = ctx.clock.now().seconds_since(began);
        }
        turns.passes += 1;
        turns.began = Some(ctx.clock.now());
        let held_up = std::mem::take(&mut turns.held_up.last);
        let due = turns.since_turn >= turns.lost_passes();
        if held_up || !due {
            if due && !rechecks_first && limit == Limit::Turn {
                turns.deferred = Some(turns.asks());
            }
            turns.since_turn += 1;
            return Ok(());
        }
        match limit {
            Limit::Turn => {}
            Limit::WholeGate => return Ok(()),
            Limit::TooLong(seconds) => {
                timeline.forgoes_turn(Some(seconds), TURN_LIMIT_S);
                turns.forgone += u32::from(seconds > LONG_RECHECK_S);
                turns.kept.may_give_again();
                return Ok(());
            }
            Limit::CutOff => {
                timeline.forgoes_turn(None, TURN_LIMIT_S);
                turns.kept.may_give_again();
                return Ok(());
            }
        }
        if rechecks_first {
            turns.since_turn += 1;
            return Ok(());
        }
        let lost = turns.passes - 1;
        // A kept lease that is no longer this landing's is dropped before it asks for another.
        let recheck_s = turns.estimate();
        let kept = kept.and_then(|mut lease| {
            lease
                .begins_turn(ctx, ticket, lost, recheck_s)
                .then_some(lease)
        });
        if let Some(lease) = kept {
            self.start_turn(ctx, ticket, turns, timeline, lease);
            return Ok(());
        }
        let asks = turns.asks();
        if !self.take_turn(ctx, holder, ticket, turns, timeline, asks)? {
            turns.since_turn += 1;
        }
        Ok(())
    }

    /// Takes the lease for this landing's turn, as `asks` says. False when it did not get it.
    pub(in crate::land) fn take_turn(
        &self,
        ctx: &Context,
        holder: &str,
        ticket: &TicketId,
        turns: &mut Turns,
        timeline: &mut Timeline,
        asks: Asks,
    ) -> Result<bool> {
        let lost = turns.passes - 1;
        let lease = match asks {
            Asks::IfFree => Self::acquire_free_turn(ctx, holder, ticket, lost, turns.estimate())?,
            Asks::Queues => {
                let want = Want::Turn(turns);
                let lease = self.acquire(ctx, holder, ticket, lost, want)?;
                if lease.is_none() {
                    turns.kept.begins_recheck();
                }
                lease
            }
        };
        let Some(lease) = lease else { return Ok(false) };
        self.start_turn(ctx, ticket, turns, timeline, lease);
        Ok(true)
    }

    /// Begins the turn that `lease` was taken for. It lasts [`TURN_LIMIT_S`] from now.
    fn start_turn(
        &self,
        ctx: &Context,
        ticket: &TicketId,
        turns: &mut Turns,
        timeline: &mut Timeline,
        lease: HeldLease,
    ) {
        turns.kept.may_give_again();
        turns.since_turn = 0;
        turns.forgone = 0;
        let began = ctx.clock.now();
        let until = began.plus_seconds(TURN_LIMIT_S);
        turns.began = Some(began);
        turns.had_turn = true;
        *turns.turn() = Some(Turn {
            lease,
            began,
            _cores: self
                .emergency_db
                .as_ref()
                .map(|db| turn_cores::mark(db, ticket, until)),
        });
        timeline.takes_turn();
    }
}
