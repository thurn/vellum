//! The checks of a turn, which last no longer than the turn may.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;

use ignite_core::protocol::leases::TURN_LIMIT_S;

use super::super::stale::Heeds;
use super::ahead::Asked;
use super::{ASK, POLL, Turns};
use crate::server::Context;
use crate::steps;

/// What happens to the checks of a turn that reaches its limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::land) enum AtLimit {
    /// They are stopped, because the next pass has to run them again on a newer tip.
    Stops,
    /// They go on without the lease, because what they find counts on any tip.
    FreesLease,
}

impl Turns {
    /// How a run of checks heeds a `staging` that moves, whether it may end after its listing, and
    /// what happens to it at the limit of a turn. It is `on_replay` or on a `staging` commit, and
    /// its passes may `count` on any tip, so that it is not ended once begun. One that `finishes`
    /// is not ended once begun either, not even after its listing, which builds its programs.
    pub(in crate::land) fn rules(
        &self,
        on_replay: bool,
        count: bool,
        finishes: bool,
    ) -> (Heeds, bool, AtLimit) {
        // A tip move while waiting for or resetting the tree would discard a replay
        // that can still settle every outstanding check. The push still checks the tip.
        let heeds = match self.heeds() {
            _ if !on_replay || count => Heeds::Nothing,
            Heeds::Always if finishes => Heeds::BeforeItBegins,
            heeds => heeds,
        };
        let at_limit = if count {
            AtLimit::FreesLease
        } else {
            AtLimit::Stops
        };
        (heeds, !count && !finishes && self.may_skip(), at_limit)
    }

    /// Runs `work`, part of a landing's checks, stopping its commands when the turn reaches its
    /// limit, or freeing only the lease then, as `at_limit` says. `Ok(None)` when it was stopped
    /// so; the turn has then ended. Without a turn, or on a thread no activity runs, which cannot
    /// be stopped, `work` just runs. Work that runs ahead of the landing's turn goes on asking for
    /// the lease meanwhile, and is stopped when it has become useless (see [`super::ahead`]). Once
    /// the lease is granted, the rest of `work` is part of the turn. The turn also ends, and `work` goes on, when a build is
    /// deferred until a reader of the checkout ends (see `crate::build`). Work that ends the turn itself (see [`Turns::end`]) is not
    /// stopped after that.
    pub(in crate::land) fn limited<T, E>(
        &self,
        ctx: &Context,
        at_limit: AtLimit,
        work: impl FnOnce() -> std::result::Result<T, E>,
    ) -> std::result::Result<Option<T>, E> {
        let Some(activity) = steps::current().filter(|_| self.has_turn() || self.is_ahead()) else {
            return work().map(Some);
        };
        let over = AtomicBool::new(false);
        let (done, ended) = mpsc::channel::<()>();
        let (watched, slot) = (&*activity, &over);
        let result = thread::scope(|scope| {
            scope.spawn(move || {
                let mut asks = self.ahead.now.as_ref();
                loop {
                    let pause = if asks.is_some() { ASK } else { POLL };
                    if !matches!(ended.recv_timeout(pause), Err(RecvTimeoutError::Timeout))
                        || watched.stop_requested()
                    {
                        return;
                    }
                    if let Some(ahead) = asks {
                        match ahead.ask(ctx, self, at_limit == AtLimit::Stops) {
                            Asked::Waits => {}
                            Asked::Granted => asks = None,
                            Asked::Useless => {
                                slot.store(watched.stop_itself(), Ordering::SeqCst);
                                return;
                            }
                        }
                        continue;
                    }
                    // No other landing should wait for a reader in this landing's checkout.
                    if watched
                        .waits()
                        .iter()
                        .any(|what| crate::build::awaits_reader(what))
                    {
                        self.end();
                        return;
                    }
                    let turn = self.turn();
                    let Some(began) = turn.as_ref().map(|turn| turn.began) else {
                        return;
                    };
                    if ctx.clock.now().seconds_since(began) >= TURN_LIMIT_S {
                        if at_limit == AtLimit::FreesLease {
                            drop(turn);
                            self.end();
                            return;
                        }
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
            // A build for an older tip was stopped because the turn has just begun.
            if self.ahead_stopped().is_none() {
                self.end();
            }
            return Ok(None);
        }
        result.map(Some)
    }
}
