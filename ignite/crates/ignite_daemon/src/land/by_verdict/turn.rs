//! A landing's turn: the `staging` lease held through a replay's recheck, so that the tip cannot
//! move under it.
//!
//! A landing by verdict rechecks its replay first and takes the lease only for the push. When
//! `staging` moves meanwhile, the recheck starts again on the new tip. On 2026-12-22 a landing of
//! one display fix passed its gate at 9:52 PM Pacific and then rechecked on five tips in a row,
//! for 24, 21, 10, 19 and 4 minutes, before it landed at 11:11 PM: `staging` moved about every 5
//! minutes, so a longer recheck nearly always lost.
//!
//! So a landing that has lost [`LOST_PASSES`] passes takes the lease before its next replay and
//! holds it through the recheck and the push. Its recheck builds only what the commits since its
//! last one changed, in the landing tree of that pass, which it keeps ([`KeptTree`]). Landings
//! that wait each keep one tree at most, and the one whose turn it is already has its own, so
//! they cannot block each other.
//!
//! The turn ends, and the lease is free again, after [`TURN_LIMIT_S`], when a recheck fails, when
//! no landing tree is free within [`TREE_WAIT_S`], and whenever the landing ends. A landing whose
//! turn ended without a push goes on as before it, and has another turn after losing
//! [`LOST_PASSES`] more passes.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use ignite_core::ids::{Commit, TicketId};
use ignite_core::time::Timestamp;
use ignite_core::traits::Result;

use super::super::env::{GateTree, LandTrees};
use super::super::lease::HeldLease;
use super::super::turn_cores::{self, Marked};
use super::Landing;
use crate::server::Context;
use crate::steps;

/// The passes a landing loses before it takes a turn.
const LOST_PASSES: u32 = 2;

/// How long a turn may last. Every other landing waits for it, so it must end even when the
/// recheck does not. An incremental recheck took 4 minutes in the landing described above, and
/// twice that leaves room for a busy machine.
pub(super) const TURN_LIMIT_S: f64 = 8.0 * 60.0;

/// How long a landing waits for a landing tree during its turn. Trees are held for minutes, and
/// waiting for one with the lease would stop every other landing for as long.
pub(super) const TREE_WAIT_S: f64 = 30.0;

/// How often the time a turn has lasted is read. Tests poll quickly, against a fake clock.
const POLL: Duration = if cfg!(test) {
    Duration::from_millis(1)
} else {
    Duration::from_secs(5)
};

/// The lease held for a turn.
struct Turn {
    lease: HeldLease,
    began: Timestamp,
    _cores: Option<Marked>,
}

/// A landing tree kept leased between two passes. It is freed when this is dropped.
pub(super) struct KeptTree {
    trees: Arc<dyn LandTrees>,
    tree: Option<GateTree>,
    built: Commit,
}

impl KeptTree {
    pub(super) fn new(trees: Arc<dyn LandTrees>, tree: GateTree, built: Commit) -> KeptTree {
        KeptTree {
            trees,
            tree: Some(tree),
            built,
        }
    }

    /// Gives up the guard because the landing leased `tree` again. A tree other than the kept
    /// one frees the kept one.
    pub(super) fn leased_again(mut self, tree: &GateTree) {
        if self.tree.as_ref() == Some(tree) {
            self.tree = None;
        }
    }
}

impl Drop for KeptTree {
    fn drop(&mut self) {
        if let Some(tree) = self.tree.take()
            && let Err(error) = self.trees.release_landing(&tree.tree, Some(&self.built))
        {
            eprintln!("ignite: landing tree {} not freed: {error}", tree.tree);
        }
    }
}

/// The passes of one landing's push loop, and its turn while it has one.
#[derive(Default)]
pub(super) struct Turns {
    /// The passes begun, this one included.
    passes: u32,
    /// The passes begun since the loop started or the last turn ended.
    since_turn: u32,
    turn: Option<Turn>,
    pub(super) kept: Option<KeptTree>,
}

impl Turns {
    pub(super) fn has_turn(&self) -> bool {
        self.turn.is_some()
    }

    /// Whether this pass is the last before a turn, so that its landing tree is kept for it.
    pub(super) fn keeps_tree(&self) -> bool {
        self.turn.is_none() && self.since_turn >= LOST_PASSES
    }

    /// Ends the turn, if there is one, and frees the lease.
    pub(super) fn end(&mut self) {
        self.turn = None;
    }

    /// Runs `work`, part of a recheck, stopping its commands when the turn reaches
    /// [`TURN_LIMIT_S`]. `Ok(None)` when it was stopped so; the turn has then ended. Without a
    /// turn, or on a thread no activity runs, which cannot be stopped, `work` just runs.
    pub(super) fn limited<T, E>(
        &mut self,
        ctx: &Context,
        work: impl FnOnce() -> std::result::Result<T, E>,
    ) -> std::result::Result<Option<T>, E> {
        let (Some(turn), Some(activity)) = (&self.turn, steps::current()) else {
            return work().map(Some);
        };
        let began = turn.began;
        let over = AtomicBool::new(false);
        let (done, ended) = mpsc::channel::<()>();
        let (watched, slot) = (&*activity, &over);
        let result = thread::scope(|scope| {
            scope.spawn(move || {
                while matches!(ended.recv_timeout(POLL), Err(RecvTimeoutError::Timeout)) {
                    if watched.stop_requested() {
                        return;
                    }
                    if ctx.clock.now().seconds_since(began) >= TURN_LIMIT_S {
                        slot.store(watched.stop_itself(), Ordering::SeqCst);
                        return;
                    }
                }
            });
            let result = work();
            drop(done);
            result
        });
        // A stop that someone else asked for stays, and the landing answers as stopped. Work
        // that finished before it saw the stop counts.
        if over.load(Ordering::SeqCst) && activity.withdraw_own_stop() && result.is_err() {
            self.end();
            return Ok(None);
        }
        result.map(Some)
    }
}

impl Landing {
    /// Begins a pass of the push loop. A landing that has lost [`LOST_PASSES`] passes since it
    /// began, or since its last turn, first takes the lease for its turn.
    pub(super) fn begin_pass(
        &self,
        ctx: &Context,
        holder: &str,
        ticket: &TicketId,
        turns: &mut Turns,
    ) -> Result<()> {
        turns.end();
        turns.passes += 1;
        if turns.since_turn < LOST_PASSES {
            turns.since_turn += 1;
            return Ok(());
        }
        turns.since_turn = 0;
        let lease = self.acquire(ctx, holder, ticket, turns.passes - 1, true)?;
        let began = ctx.clock.now();
        let until = began.plus_seconds(TURN_LIMIT_S);
        turns.turn = Some(Turn {
            lease,
            began,
            _cores: self
                .emergency_db
                .as_ref()
                .map(|db| turn_cores::mark(db, ticket, until)),
        });
        Ok(())
    }

    /// The lease for the push: the turn's, or one taken now.
    pub(super) fn push_lease(
        &self,
        ctx: &Context,
        holder: &str,
        ticket: &TicketId,
        turns: &mut Turns,
    ) -> Result<HeldLease> {
        match turns.turn.take() {
            Some(turn) => Ok(turn.lease),
            None => self.acquire(ctx, holder, ticket, turns.passes - 1, false),
        }
    }
}
