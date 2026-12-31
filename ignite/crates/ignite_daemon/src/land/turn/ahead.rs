//! Running the checks of a landing's turn while the landing still waits for the lease.
//!
//! A turn (see [`super`]) stops every other landing, so what it compiles costs them all. From 12:40
//! to 2:33 PM Pacific on December 30, 2026, 57 landings waited about 535 minutes in all for another
//! landing's turn. In 35 of them the turn that followed ran `clippy` for 17 to 205 seconds, after a
//! wait of up to 37 minutes in which the landing had built nothing.
//!
//! So a landing by verdict that is first or second in the queue, and keeps a landing tree, replays
//! its change onto the newest `staging` and runs the recheck there, once for each tip (see
//! `Landing::check_ahead`). Its turn then finds the verdicts and the builds. Only what `staging`
//! changed since is left to run, by the rules that hold between any two passes.
//!
//! The hub drops a waiter that has not asked for a minute, so a thread goes on asking for the lease
//! during the run. When the hub grants it, the turn begins at that moment. A run on the present tip
//! goes on as part of the turn, up to its limit. One on an older tip is stopped, and the turn
//! continues in its tree with the crates it had compiled.
//!
//! Such a run never lands anything. The pass after it plans its recheck on the tip it then reads,
//! and pushes only when every check has a verdict that holds there.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use rusqlite::Connection;

use ignite_core::ids::{Commit, TicketId};

use super::super::env::LandTrees;
use super::super::kept_tree::round_holds;
use super::super::lease::{ask, said, turn_of};
use super::super::short;
use super::{Landing, Turn, Turns};
use crate::server::Context;
use crate::steps;

/// The runs of a landing's checks ahead of its turn.
#[derive(Default)]
pub(super) struct Runs {
    /// Whether the landing may begin one.
    allowed: bool,
    /// The one under way.
    pub(super) now: Option<Waits>,
    /// Whether the last wait for a turn got the lease during a run, and the turn ended with it.
    pub(super) spent: bool,
}

impl Runs {
    pub(super) fn allowed() -> Runs {
        Runs {
            allowed: true,
            ..Runs::default()
        }
    }
}

/// The place in the queue of a landing that runs its checks ahead of its turn.
pub(in crate::land) struct Waits {
    holder: String,
    ticket: TicketId,
    lost: u32,
    /// How long the landing expected its recheck to take as the run began.
    recheck_s: Option<f64>,
    trees: Arc<dyn LandTrees>,
    db: Option<Arc<Mutex<Connection>>>,
    /// The tip that the checks run on.
    onto: Commit,
    /// The landings whose turn this one has waited for.
    waited_for: Mutex<Vec<String>>,
    /// Whether the lease was granted during the run.
    granted: AtomicBool,
    /// Why the run was stopped, if it was for another reason than the limit of a turn.
    stopped: Mutex<Option<String>>,
    /// [`Turns::passes`] and [`Turns::since_turn`] as the run began. It is no pass of its own.
    counts: (u32, u32),
}

/// What the hub's answer means for a run ahead of a turn.
pub(super) enum Asked {
    /// The landing still waits.
    Waits,
    /// The turn has begun, and the run goes on in it.
    Granted,
    /// The run is of no more use.
    Useless,
}

impl Waits {
    /// Asks for the lease once. The turn begins in `turns` when it is granted. A run on an older
    /// tip is then useless if its results `hold_there` only.
    pub(super) fn ask(&self, ctx: &Context, turns: &Turns, hold_there: bool) -> Asked {
        let payload = said(ctx, &self.ticket, true, self.recheck_s);
        // Without an answer the landing asks again, here or once the run has ended.
        let Ok(answer) = ask(ctx, &self.holder, payload, Some(self.lost), true) else {
            return Asked::Waits;
        };
        let mut waited_for = (self.waited_for.lock()).unwrap_or_else(PoisonError::into_inner);
        let mut lease = match answer {
            Ok(lease) => lease,
            Err(busy) => {
                if let Some(whose) = turn_of(&busy)
                    && waited_for.last() != Some(&whose)
                {
                    waited_for.push(whose);
                }
                // No landing gets the lease before such a round has had its tree.
                if round_holds(&busy, &ctx.machine) && self.trees.replay_waits() {
                    self.stop("a round that holds the lease needs a landing tree".to_owned());
                    return Asked::Useless;
                }
                return Asked::Waits;
            }
        };
        lease.waited_for.clone_from(&waited_for);
        self.granted.store(true, Ordering::SeqCst);
        *turns.turn() = Some(Turn::new(ctx, lease, &self.ticket, self.db.as_ref()));
        let staging = &ctx.config.repository.staging;
        match ctx.git.tip(staging) {
            Ok(tip) if hold_there && tip != self.onto => {
                self.stop(format!(
                    "{staging} had moved from {} to {} when this landing's turn began",
                    short(&self.onto),
                    short(&tip)
                ));
                Asked::Useless
            }
            // The pass reads the tip again before it pushes.
            _ => Asked::Granted,
        }
    }

    fn stop(&self, why: String) {
        *(self.stopped.lock()).unwrap_or_else(PoisonError::into_inner) = Some(why);
    }
}

impl Turns {
    /// Whether the landing may run its checks ahead of a turn: it keeps a tree for them, and they
    /// can be stopped.
    pub(in crate::land) fn may_build_ahead(&self) -> bool {
        self.ahead.allowed && self.kept.is_some() && steps::current().is_some()
    }

    /// Whether a landing whose pass lost the tip while it waited to push keeps its place in the
    /// queue for its turn. After a pass that was a turn it would not keep the lease either
    /// ([`Turns::keep_lease`]).
    pub(in crate::land) fn keeps_place(&self) -> bool {
        self.may_build_ahead() && self.since_turn > 0
    }

    pub(in crate::land) fn is_ahead(&self) -> bool {
        self.ahead.now.is_some()
    }

    /// Why the run ahead of the turn was stopped, unless the turn reached its limit in it.
    pub(in crate::land) fn ahead_stopped(&self) -> Option<String> {
        let stopped = &self.ahead.now.as_ref()?.stopped;
        (stopped.lock())
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Whether the lease was granted during the last run ahead of a turn.
    pub(in crate::land) fn granted_ahead(&self) -> bool {
        self.has_turn() || self.ahead.spent
    }

    /// Whether the lease was granted during the run ahead of the turn that is under way.
    pub(in crate::land) fn granted_now(&self) -> bool {
        let now = self.ahead.now.as_ref();
        now.is_some_and(|waits| waits.granted.load(Ordering::SeqCst))
    }

    /// The tip that the run ahead of the turn is for.
    pub(in crate::land) fn ahead_onto(&self) -> Option<Commit> {
        self.ahead.now.as_ref().map(|waits| waits.onto.clone())
    }

    pub(in crate::land) fn begin_ahead(&mut self, mut waits: Waits) {
        waits.counts = (self.passes, self.since_turn);
        self.ahead.now = Some(waits);
    }

    /// Ends the run ahead of the turn. When its checks did not `pass`, so does a turn that began
    /// in it.
    pub(in crate::land) fn end_ahead(&mut self, pass: bool) {
        let Some(waits) = self.ahead.now.take() else {
            return;
        };
        (self.passes, self.since_turn) = waits.counts;
        if !pass {
            self.end();
        }
        self.ahead.spent = waits.granted.load(Ordering::SeqCst) && !self.has_turn();
    }
}

impl Landing {
    /// The place in the queue of the landing of `ticket`, for a run of its checks on `onto`.
    pub(in crate::land) fn waits_for(
        &self,
        holder: &str,
        ticket: &TicketId,
        lost: u32,
        recheck_s: Option<f64>,
        onto: &Commit,
        waited_for: &[String],
    ) -> Waits {
        Waits {
            holder: holder.to_owned(),
            ticket: ticket.clone(),
            lost,
            recheck_s,
            trees: self.trees.clone(),
            db: self.emergency_db.clone(),
            onto: onto.clone(),
            waited_for: Mutex::new(waited_for.to_vec()),
            granted: AtomicBool::new(false),
            stopped: Mutex::default(),
            counts: (0, 0),
        }
    }
}
