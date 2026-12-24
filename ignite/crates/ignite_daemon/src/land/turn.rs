//! A landing's turn: the `staging` lease held through a landing's last checks, so that the tip
//! cannot move under them.
//!
//! A landing by verdict rechecks its replay first and takes the lease only for the push. When
//! `staging` moves meanwhile, the recheck starts again on the new tip. On 2026-12-22 a landing of
//! one display fix passed its gate at 9:52 PM Pacific and then rechecked on five tips in a row,
//! for 24, 21, 10, 19 and 4 minutes, before it landed at 11:11 PM: `staging` moved about every 5
//! minutes, so a longer recheck nearly always lost.
//!
//! So a landing that has lost [`LOST_PASSES`] passes takes the lease before its next replay and
//! holds it through the recheck and the push. One whose last recheck took at most
//! [`SHORT_RECHECK_S`] does so after a single lost pass. From 8:00 to 9:30 AM Pacific on
//! 2026-12-23, six cloud landings by verdict lost 12 passes, 3,394 seconds, and most of those
//! rechecks took under 4 minutes. It takes this early turn only when the lease is free: in a
//! simulation of that window, landings that queued for one made each other wait 10 to 30%
//! longer for the lease, while a landing that rechecks meanwhile loses nothing by asking.
//!
//! A landing without a turn finds out that it lost a pass when it takes the lease for its push.
//! It used to give the lease back and ask again for its turn, and another landing could take it
//! in between. When its recheck was short, it now keeps the lease as its turn
//! ([`Turns::keep_lease`]). Taking a turn for the first pass too would hold the lease through
//! nearly every recheck: in a simulation of the landings of 2026-12-23 that made the others wait
//! up to 45% longer for the lease and landed nothing sooner.
//!
//! A turn's recheck builds only what the commits since its last one changed, in the landing tree of that pass, which it keeps ([`KeptTree`]). Landings
//! that wait each keep one tree at most, and the one whose turn it is already has its own, so
//! they cannot block each other.
//!
//! A change to Ignite's own source is gated on the exact tip instead (`Landing::land_at`), and in
//! a cloud container, which has no express lane, each pass runs that gate. On 2026-12-23 such a
//! landing lost four passes in a row to a moved tip, 42 minutes in all, because only landings by
//! verdict had turns. It takes them by the same rules now, but only for a pass that judges again
//! just the families the exact tip is for (see `Landing::exact_tip_families`): a pass that runs
//! the whole gate would hold the lease too long.
//!
//! A turn that is too short for the checks holds up every other landing for nothing. On the same
//! day a cloud landing whose passes took 12 to 14 minutes lost two turns of 8 minutes each. So a
//! landing on the exact tip times its passes ([`Turns::measure`]), and its turn lasts as long as
//! they say it needs, up to [`LONGEST_TURN_S`]. When even that is too short, it takes no turn.
//!
//! A landing on the exact tip takes its first turn after one lost pass when that pass was short
//! enough to finish in a turn ([`Turns::fits`]). Nearly every package of Ignite depends on the
//! same few crates, so a commit to one of them sends every check back to be judged. From 8:00 to
//! 9:30 AM Pacific on 2026-12-23, three cloud landings lost 6 passes of 9 to 11 minutes each.
//!
//! One of them lost a pass in each of three `ignite land` commands: a rebase after a lost pass
//! found a conflict, which the worker resolved before landing again. So the lost passes
//! of a ticket are kept for [`REMEMBERED_S`] ([`Landing::turns_of`]), and the next `ignite land`
//! may begin with its turn, although that pass runs the whole gate. A gate that fails, or a turn
//! that ends without a push for any reason but a conflict, forgets them.
//!
//! A check that fails on `staging` as well can only be filed while the tip stands still. A pass
//! of a landing by verdict that loses the tip during that comparison remembers the check
//! ([`Turns::fails_on_staging`]). The later passes run it on the `staging` commit before the
//! recheck, so that a turn holds the lease until the regression is filed.
//!
//! From 3:39 to 4:16 PM Pacific that day, three landings by verdict in a row held the lease for
//! 13, 8 and 15 minutes to run such a check on `staging` and then on the replay, and none of them
//! landed. 16 landings were waiting for the lease by 4:06 PM. The length of their turns had been
//! taken from the replay's checks alone. It now counts both runs ([`Turns::recheck_limit`]), and
//! a landing that needs more than [`LONGEST_TURN_S`] takes no turn. It goes on without one, and
//! gives up after losing [`MAX_FORGONE`] such passes. A cloud landing needs no turn to have such
//! a check answered for (see `Landing::judge_on_staging`).
//!
//! The landing tree kept for a turn stays leased while the landing waits for the lease. Given
//! back, it would have to be found again within [`TREE_WAIT_S`], and another landing would have
//! built in it meanwhile, so the turn would hold the lease for a cold build.
//!
//! The turn ends, and the lease is free again, at its limit, when a check fails, when
//! no landing tree is free within [`TREE_WAIT_S`], and whenever the landing ends. A landing whose
//! turn ended without a push goes on as before it, and has another turn after losing as many
//! passes again.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use ignite_core::ids::{CheckName, Commit, TicketId};
use ignite_core::protocol::client::Exit;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::time::Timestamp;
use ignite_core::traits::Result;
use ignite_store::local::land_lost_passes;

use super::env::{GateTree, LandTrees};
use super::lease::HeldLease;
use super::timeline::Timeline;
use super::turn_cores::{self, Marked};
use super::{Landing, Stop, line, stop};
use crate::checks::GateRun;
use crate::server::Context;
use crate::steps;

/// The passes a landing loses before it takes a turn, unless [`Turns::lost_passes`] says fewer.
const LOST_PASSES: u32 = 2;

/// The passes after which a landing by verdict gives up. Most passes reuse the gate, so a
/// verdict landing can retry more often than a strict landing before giving up.
const MAX_PASSES: u32 = 20;

/// The passes a landing by verdict may lose that would have been its turn, had a turn been long
/// enough for its recheck. It then gives up. Such a recheck takes over a quarter of an hour, so
/// [`MAX_PASSES`] of them could take all day.
const MAX_FORGONE: u32 = 3;

/// How long a ticket's lost passes count for its next `ignite land`: long enough to resolve a
/// conflict in.
const REMEMBERED_S: f64 = 60.0 * 60.0;

/// The passes a landing loses before it takes a turn that is known to be short enough.
const LOST_PASSES_SHORT: u32 = 1;

/// The longest a recheck may have taken for the next one to count as short.
const SHORT_RECHECK_S: f64 = 4.0 * 60.0;

/// How long a turn may last. Every other landing waits for it, so it must end even when the
/// recheck does not. An incremental recheck took 4 minutes in the landing described above, and
/// twice that leaves room for a busy machine. A landing whose passes are known to take longer
/// gets a longer turn (see [`Turns::limit`]).
pub(super) const TURN_LIMIT_S: f64 = 8.0 * 60.0;

/// The longest a turn may last, however long the landing's passes take.
pub(crate) const LONGEST_TURN_S: f64 = 15.0 * 60.0;

/// How much longer than the pass it is measured by a turn may last.
const MARGIN: f64 = 1.25;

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
///
/// A cloud container's checkout is kept so after every pass (see [`LandTrees::lends_only_tree`]).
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

/// How long a pass may hold the lease for a turn, if it may be one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Limit {
    /// A turn of this many seconds.
    Lasts(f64),
    /// No turn: the pass may have to run the whole gate.
    WholeGate,
    /// No turn: the checks it would run took this many seconds the last time, more than
    /// [`LONGEST_TURN_S`].
    TooShort(f64),
}

/// How long a pass of this landing took.
#[derive(Clone, Copy)]
struct Measured {
    seconds: f64,
    /// Whether it judged just the families that a turn judges. A pass that judged others too,
    /// as the first one does, can make a turn longer but never rules one out.
    same: bool,
}

/// The passes of one landing's push loop, and its turn while it has one.
#[derive(Default)]
pub(super) struct Turns {
    /// The passes begun, this one included.
    passes: u32,
    /// The passes begun since the loop started or the last turn ended.
    since_turn: u32,
    /// When this pass began, after any wait for the lease of its turn.
    began: Option<Timestamp>,
    /// The last measure of how long a turn's checks take.
    measured: Option<Measured>,
    /// The seconds of the longest pass measured, by this `ignite land` or the ticket's last one.
    longest_s: f64,
    /// How many seconds the checks of the last recheck of a landing by verdict ran on its
    /// replay.
    recheck_s: Option<f64>,
    /// How many seconds the checks of [`Turns::fails_on_staging`] last ran on a `staging`
    /// commit.
    staging_s: f64,
    /// Whether a turn of [`LONGEST_TURN_S`] ended before its recheck did, and no recheck has
    /// been timed since.
    outlasted: bool,
    /// The passes that would have been turns, had one been long enough for the recheck.
    forgone: u32,
    /// The result keys of the checks that failed on an earlier pass's replay and on the
    /// `staging` commit under it, in a pass that was lost before they could be filed. The next
    /// passes run them on `staging` first (see `Landing::judge_on_staging`).
    pub(super) fails_on_staging: Vec<ResultKey>,
    /// Whether a turn was cut off at its limit and no pass has completed since. The next one
    /// finds the checks that the turn finished in the result cache, so its time says nothing.
    cut_off: bool,
    /// The limit of the last turn, in seconds; 0 before the first.
    limit_s: f64,
    /// The turn, while the landing has one. Behind a lock so that the checks that run in it can
    /// end it as soon as one fails.
    turn: Mutex<Option<Turn>>,
    /// The lease that this pass took for its push, kept for the next one, which is a turn.
    kept_lease: Option<HeldLease>,
    pub(super) kept: Option<KeptTree>,
}

impl Turns {
    pub(super) fn has_turn(&self) -> bool {
        self.turn().is_some()
    }

    fn turn(&self) -> MutexGuard<'_, Option<Turn>> {
        self.turn.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether this landing has had no turn yet and its longest measured pass, with [`MARGIN`],
    /// fits in one. It then takes its first turn after one lost pass.
    fn fits(&self) -> bool {
        self.limit_s == 0.0 && self.longest_s > 0.0 && self.longest_s * MARGIN <= LONGEST_TURN_S
    }

    /// Whether this `ignite land` has begun no pass yet and the ticket's last one lost a pass.
    pub(super) fn waited_before(&self) -> bool {
        self.began.is_none() && self.passes > 0
    }

    /// How many seconds the checks of the next recheck take if they take as long as the last
    /// time, with those it first runs on the `staging` commit.
    fn recheck_needs(&self) -> Option<f64> {
        let on_staging = if self.fails_on_staging.is_empty() {
            0.0
        } else {
            self.staging_s
        };
        self.recheck_s.map(|seconds| seconds + on_staging)
    }

    /// Whether the next recheck takes at most [`SHORT_RECHECK_S`] by that measure.
    fn short_recheck(&self) -> bool {
        self.recheck_needs().is_some_and(|s| s <= SHORT_RECHECK_S)
    }

    /// The passes to lose before a turn: fewer when the last recheck was short, or for a
    /// landing on the exact tip whose passes fit in a turn ([`Turns::fits`]).
    fn lost_passes(&self) -> u32 {
        if self.short_recheck() || self.fits() {
            LOST_PASSES_SHORT
        } else {
            LOST_PASSES
        }
    }

    /// Notes that this pass's checks ran on its replay for `seconds`. The recheck after a turn
    /// that was cut off repeats only what the turn did not finish, so its time is no measure.
    pub(super) fn note_recheck(&mut self, seconds: f64) {
        if !std::mem::take(&mut self.cut_off) {
            self.recheck_s = Some(seconds);
            self.outlasted = false;
        }
    }

    /// Notes that this pass ran checks on the `staging` commit for `seconds`, before its recheck
    /// or to compare a failure of it. After a turn that was cut off this is no measure either.
    pub(super) fn note_on_staging(&mut self, seconds: f64) {
        if !self.cut_off {
            self.staging_s = seconds;
        }
    }

    /// Why a landing by verdict that has begun `passes` passes ends instead of beginning
    /// another, if it does. The last one was lost because of `last_cause`.
    pub(super) fn gives_up(&self, passes: u32, staging: &str, last_cause: &str) -> Option<Stop> {
        if passes >= MAX_PASSES {
            let why = format!(
                "gave up after {MAX_PASSES} passes: {staging} moved or refused the push every \
                 time (last: {last_cause})"
            );
            let next = "wait a minute, then run ignite land again";
            return Some(stop(
                Exit::Conflict,
                &[line("failed", why), line("next", next)],
            ));
        }
        if self.forgone < MAX_FORGONE {
            return None;
        }
        let mut lines = vec![line(
            "failed",
            format!(
                "gave up after {passes} passes: {staging} moved during every recheck, and one \
                 takes longer than the {:.0} minutes a landing may hold the {staging} lease \
                 (last: {last_cause})",
                LONGEST_TURN_S / 60.0
            ),
        )];
        let failing = self.fails_on_staging.iter().map(|key| &key.check);
        lines.extend(failing.map(|check: &CheckName| {
            line(
                "known",
                format!("{check} fails on {staging} too, which had moved before it could be filed"),
            )
        }));
        lines.push(line(
            "next",
            "run ignite land again: it keeps what has passed. If it gives up again, release with \
             these lines",
        ));
        Some(stop(Exit::Conflict, &lines))
    }

    /// How long the next turn of a landing by verdict may last: [`MARGIN`] times what its
    /// recheck needs, from [`TURN_LIMIT_S`] to [`LONGEST_TURN_S`]. No turn when it needs more
    /// than that, because a turn that is cut off holds up every other landing and lands nothing.
    pub(super) fn recheck_limit(&self) -> Limit {
        let needed = self.recheck_needs().unwrap_or(0.0);
        if self.outlasted || needed > LONGEST_TURN_S {
            return Limit::TooShort(needed.max(LONGEST_TURN_S));
        }
        Limit::Lasts((needed * MARGIN).clamp(TURN_LIMIT_S, LONGEST_TURN_S))
    }

    /// Whether the next pass is a turn if this one is lost, so that its landing tree is kept
    /// for it. Ask after [`Turns::note_recheck`].
    pub(super) fn keeps_tree(&self) -> bool {
        !self.has_turn() && self.since_turn >= self.lost_passes()
    }

    /// Keeps `lease`, taken for the push of a pass that found the tip moved, so that the next
    /// pass is this landing's turn. Frees it after a long recheck, which takes its turn by the
    /// rule of [`LOST_PASSES`], and after a pass that was a turn, whose lease did not keep the
    /// tip still.
    pub(super) fn keep_lease(&mut self, lease: HeldLease) {
        let was_turn = self.since_turn == 0;
        if self.short_recheck() && !was_turn {
            self.kept_lease = Some(lease);
        }
    }

    /// Ends the turn, if there is one, and frees the lease.
    pub(super) fn end(&self) {
        // Releasing the lease asks the hub, so the lock is not held meanwhile.
        let ended = self.turn().take();
        drop(ended);
    }

    /// Notes how long this pass took up to now, when its checks have passed and it is about to
    /// ask for the lease. `gated` is its gate and `exact_tip` the families a turn judges (see
    /// `Landing::exact_tip_families`). A pass that carried one of them over is shorter than a
    /// turn may be, so it is no measure.
    pub(super) fn measure(&mut self, ctx: &Context, gated: &GateRun, exact_tip: &[String]) {
        let Some(began) = self.began else { return };
        let of_turn = |family: &&String| exact_tip.contains(*family);
        if gated.carried.iter().any(|family| of_turn(&family)) {
            return;
        }
        if std::mem::take(&mut self.cut_off) {
            return;
        }
        let same = gated
            .scoped
            .iter()
            .filter(|family| !gated.carried.contains(*family))
            .all(|family| of_turn(&family));
        let seconds = ctx.clock.now().seconds_since(began);
        self.longest_s = self.longest_s.max(seconds);
        if same || !self.measured.is_some_and(|measured| measured.same) {
            self.measured = Some(Measured { seconds, same });
        }
    }

    /// How long this landing's next turn may last: [`MARGIN`] times its last measured pass,
    /// from [`TURN_LIMIT_S`] to [`LONGEST_TURN_S`].
    pub(super) fn limit(&self) -> Limit {
        match self.measured {
            Some(Measured {
                seconds,
                same: true,
            }) if seconds > LONGEST_TURN_S => Limit::TooShort(seconds),
            Some(Measured { seconds, .. }) => {
                Limit::Lasts((seconds * MARGIN).clamp(TURN_LIMIT_S, LONGEST_TURN_S))
            }
            None => Limit::Lasts(TURN_LIMIT_S),
        }
    }

    /// Why a pass ended whose turn reached its limit before `work` was done. The landing needs
    /// more than that limit, so its next turn is longer, if it can be.
    pub(super) fn over_limit(&mut self, work: &str) -> String {
        let known = self.measured.map_or(0.0, |measured| measured.seconds);
        self.measured = Some(Measured {
            seconds: known.clamp(self.limit_s, LONGEST_TURN_S),
            same: true,
        });
        self.recheck_s = self.recheck_s.map(|seconds| seconds.max(self.limit_s));
        self.outlasted = self.limit_s >= LONGEST_TURN_S;
        self.cut_off = true;
        format!(
            "this landing's turn ended after {:.0} minutes, before its {work} did",
            self.limit_s / 60.0
        )
    }

    /// Runs `work`, part of a landing's checks, stopping its commands when the turn reaches its
    /// limit. `Ok(None)` when it was stopped so; the turn has then ended. Without a
    /// turn, or on a thread no activity runs, which cannot be stopped, `work` just runs. Work
    /// that ends the turn itself (see [`Turns::end`]) is not stopped after that.
    pub(super) fn limited<T, E>(
        &self,
        ctx: &Context,
        work: impl FnOnce() -> std::result::Result<T, E>,
    ) -> std::result::Result<Option<T>, E> {
        let Some(activity) = steps::current().filter(|_| self.has_turn()) else {
            return work().map(Some);
        };
        let over = AtomicBool::new(false);
        let (done, ended) = mpsc::channel::<()>();
        let (watched, slot) = (&*activity, &over);
        let result = thread::scope(|scope| {
            scope.spawn(move || {
                while matches!(ended.recv_timeout(POLL), Err(RecvTimeoutError::Timeout)) {
                    if watched.stop_requested() {
                        return;
                    }
                    let turn = self.turn();
                    let Some(began) = turn.as_ref().map(|turn| turn.began) else {
                        return;
                    };
                    if ctx.clock.now().seconds_since(began) >= self.limit_s {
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
    /// The turns of a landing of `ticket` on the exact tip that begins now, with the passes the
    /// ticket's last `ignite land` lost.
    pub(super) fn turns_of(&self, ctx: &Context, ticket: &TicketId) -> Turns {
        let since = ctx.clock.now().plus_seconds(-REMEMBERED_S).millis();
        let known = self.emergency_db.as_ref().and_then(|db| {
            let conn = db.lock().unwrap_or_else(PoisonError::into_inner);
            land_lost_passes::get(&conn, ticket.as_str(), since).unwrap_or_else(|error| {
                eprintln!("ignite: the lost passes of {ticket} were not read: {error}");
                None
            })
        });
        known.map_or_else(Turns::default, |(lost, seconds)| Turns {
            passes: lost,
            since_turn: lost,
            longest_s: seconds,
            measured: Some(Measured {
                seconds,
                same: false,
            }),
            ..Turns::default()
        })
    }

    /// Keeps the passes this landing has lost for the ticket's next `ignite land`, when its next
    /// pass may already be its turn.
    fn remember_lost_passes(&self, ctx: &Context, ticket: &TicketId, turns: &Turns) {
        if !turns.fits() {
            self.forget_lost_passes(ticket);
            return;
        }
        let Some(db) = &self.emergency_db else { return };
        let conn = db.lock().unwrap_or_else(PoisonError::into_inner);
        let at = ctx.clock.now().millis();
        let (lost, seconds) = (turns.passes, turns.longest_s);
        if let Err(error) = land_lost_passes::record(&conn, ticket.as_str(), lost, seconds, at) {
            eprintln!("ignite: the lost passes of {ticket} were not kept: {error}");
        }
    }

    /// Forgets the passes `ticket` has lost.
    pub(super) fn forget_lost_passes(&self, ticket: &TicketId) {
        let Some(db) = &self.emergency_db else { return };
        let conn = db.lock().unwrap_or_else(PoisonError::into_inner);
        if let Err(error) = land_lost_passes::forget(&conn, ticket.as_str()) {
            eprintln!("ignite: the lost passes of {ticket} were not forgotten: {error}");
        }
    }

    /// Begins a pass of the push loop. A landing that has lost enough passes since it began, or
    /// since its last turn (see [`Turns::lost_passes`]), first takes the lease for its turn,
    /// which `timeline` notes. After a short recheck it already has the lease if it took it for
    /// the lost pass's push ([`Turns::keep_lease`]). Otherwise, with fewer than [`LOST_PASSES`]
    /// lost passes, it takes its turn only if the lease is free.
    /// When `limit` says that this pass may not be a turn, the next one that may be is.
    pub(super) fn begin_pass(
        &self,
        ctx: &Context,
        holder: &str,
        ticket: &TicketId,
        turns: &mut Turns,
        timeline: &mut Timeline,
        limit: Limit,
    ) -> Result<()> {
        turns.end();
        let kept = turns.kept_lease.take();
        if turns.began.is_some() {
            self.remember_lost_passes(ctx, ticket, turns);
        }
        turns.passes += 1;
        turns.began = Some(ctx.clock.now());
        if turns.since_turn < turns.lost_passes() {
            turns.since_turn += 1;
            return Ok(());
        }
        let limit_s = match limit {
            Limit::Lasts(limit_s) => limit_s,
            Limit::WholeGate => return Ok(()),
            Limit::TooShort(seconds) => {
                timeline.forgoes_turn(seconds, LONGEST_TURN_S);
                turns.forgone += 1;
                return Ok(());
            }
        };
        let lost = turns.passes - 1;
        // A kept lease that is no longer this landing's is dropped before it asks for another.
        let kept = kept.and_then(|mut lease| lease.begins_turn(ctx, ticket, lost).then_some(lease));
        let lease = if let Some(lease) = kept {
            lease
        } else if turns.since_turn < LOST_PASSES && !turns.fits() {
            let Some(lease) = Self::acquire_free_turn(ctx, holder, ticket, lost)? else {
                turns.since_turn += 1;
                return Ok(());
            };
            lease
        } else {
            self.acquire(ctx, holder, ticket, lost, true)?
        };
        turns.since_turn = 0;
        turns.forgone = 0;
        let began = ctx.clock.now();
        let until = began.plus_seconds(limit_s);
        turns.began = Some(began);
        turns.limit_s = limit_s;
        *turns.turn() = Some(Turn {
            lease,
            began,
            _cores: self
                .emergency_db
                .as_ref()
                .map(|db| turn_cores::mark(db, ticket, until)),
        });
        timeline.takes_turn();
        Ok(())
    }

    /// The lease for the push: the turn's, or one taken now.
    pub(super) fn push_lease(
        &self,
        ctx: &Context,
        holder: &str,
        ticket: &TicketId,
        turns: &Turns,
    ) -> Result<HeldLease> {
        let turn = turns.turn().take();
        match turn {
            Some(turn) => Ok(turn.lease),
            None => self.acquire(ctx, holder, ticket, turns.passes - 1, false),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(seconds: f64, same: bool) -> Turns {
        Turns {
            measured: Some(Measured { seconds, same }),
            ..Turns::default()
        }
    }

    #[test]
    fn a_turn_lasts_as_long_as_the_last_pass_needs_up_to_fifteen_minutes() {
        assert_eq!(Turns::default().limit(), Limit::Lasts(480.0));
        assert_eq!(after(300.0, true).limit(), Limit::Lasts(480.0));
        assert_eq!(after(600.0, true).limit(), Limit::Lasts(750.0));
        assert_eq!(after(854.0, true).limit(), Limit::Lasts(900.0));
        assert_eq!(after(901.0, true).limit(), Limit::TooShort(901.0));
        // The whole gate takes longer than the families that a turn judges.
        assert_eq!(after(2000.0, false).limit(), Limit::Lasts(900.0));
    }

    #[test]
    fn a_recheck_of_four_minutes_needs_one_lost_pass_and_a_longer_one_two() {
        let mut turns = Turns::default();
        assert_eq!(turns.lost_passes(), 2);
        turns.note_recheck(240.0);
        assert_eq!(turns.lost_passes(), 1);
        turns.note_recheck(241.0);
        assert_eq!(turns.lost_passes(), 2);
    }

    #[test]
    fn a_turn_lasts_as_long_as_the_last_runs_on_staging_and_the_replay_need() {
        let mut turns = Turns::default();
        assert_eq!(turns.recheck_limit(), Limit::Lasts(480.0));
        turns.note_recheck(600.0);
        assert_eq!(turns.recheck_limit(), Limit::Lasts(750.0));
        turns.note_on_staging(200.0);
        assert_eq!(turns.recheck_limit(), Limit::Lasts(750.0));
        turns.fails_on_staging.push(ResultKey {
            check: "unit:both".parse().unwrap(),
            hash: "0".repeat(64).parse().unwrap(),
            platform: None,
        });
        assert_eq!(turns.recheck_limit(), Limit::Lasts(900.0));
        // A pass that is lost during the run on `staging` measures only that run.
        turns.note_on_staging(301.0);
        assert_eq!(turns.recheck_limit(), Limit::TooShort(901.0));
    }

    #[test]
    fn a_landing_whose_longest_turn_was_cut_off_takes_none_until_a_recheck_is_timed() {
        let mut turns = Turns {
            limit_s: LONGEST_TURN_S,
            ..Turns::default()
        };
        turns.note_recheck(700.0);
        turns.over_limit("recheck");
        assert_eq!(turns.recheck_limit(), Limit::TooShort(900.0));
        // This one repeats only what the turn did not finish.
        turns.note_recheck(30.0);
        assert_eq!(turns.recheck_limit(), Limit::TooShort(900.0));
        turns.note_recheck(500.0);
        assert_eq!(turns.recheck_limit(), Limit::Lasts(625.0));
    }

    #[test]
    fn a_short_recheck_that_outlasts_its_turn_counts_as_long() {
        let mut turns = Turns {
            limit_s: TURN_LIMIT_S,
            ..Turns::default()
        };
        turns.note_recheck(60.0);
        turns.over_limit("recheck");
        assert_eq!(turns.lost_passes(), 2);
        // The next recheck repeats only what the turn did not finish.
        turns.note_recheck(5.0);
        assert_eq!(turns.lost_passes(), 2);
        turns.note_recheck(60.0);
        assert_eq!(turns.lost_passes(), 1);
    }

    #[test]
    fn a_turn_after_one_that_was_too_short_is_longer() {
        let mut turns = Turns {
            limit_s: 480.0,
            ..Turns::default()
        };
        assert!(turns.over_limit("checks").contains("after 8 minutes"));
        assert_eq!(turns.limit(), Limit::Lasts(600.0));
        turns.limit_s = 900.0;
        turns.over_limit("checks");
        assert_eq!(turns.limit(), Limit::Lasts(900.0));
    }
}
