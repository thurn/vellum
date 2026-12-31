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
//! [`TURN_LIMIT_S`] does so after a single lost pass. From 8:00 to 9:30 AM Pacific on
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
//! A protected landing that conflicts with a pass keeps it from pushing, so the pass waits before
//! its checks and without the lease (see `super::protection`). It takes the turn it is due after
//! that wait, and replays onto the tip it then finds. Such a pass used to run its checks without
//! the lease although its turn was due, and could lose the tip once more. On December 26, 2026 one
//! landing lost at least four passes in a row so, from 2:15 to 2:25 PM Pacific: each took its turn,
//! gave it back for the wait, and rechecked without it. A landing may also become protected during
//! the checks of a turn. The turn then ends before the push, and stays due ([`Turns::still_due`]).
//!
//! A turn's recheck builds only what the commits since its last one changed, in the landing tree
//! of that pass, which it keeps ([`Kept`]). Landings that wait each keep one tree at most, and
//! the one whose turn it is already has its own, so they cannot block each other.
//!
//! A change to Ignite's own source is gated on the exact tip instead (`Landing::land_at`), and in
//! a cloud container, which has no express lane, each pass runs that gate. On 2026-12-23 such a
//! landing lost four passes in a row to a moved tip, 42 minutes in all, because only landings by
//! verdict had turns. It takes them by the same rules now, but only for a pass that judges again
//! just the families the exact tip is for (see `Landing::exact_tip_families`): a pass that runs
//! the whole gate would hold the lease too long.
//!
//! Every other landing waits while a turn lasts, so it lasts [`TURN_LIMIT_S`] at most, and one
//! that is cut off holds them all up for nothing. Turns could once last up to 15 minutes. From
//! 3:39 to 4:16 PM Pacific on 2026-12-23, three landings by verdict in a row held the lease for
//! 13, 8 and 15 minutes and none of them landed. 16 landings were waiting for the lease by
//! 4:06 PM.
//!
//! What the next recheck needs is the time of the checks that `staging` has sent back since they
//! passed, not that of the whole last recheck ([`Turns::weigh`]). The time of a landing's first
//! recheck rules no turn out, because it includes builds that the landing tree now has. On
//! December 27, 2026 a landing's first recheck was ended after 243 seconds and its second at its
//! listing. Its third pass was refused a turn for those 243 seconds, and it lost five more.
//!
//! A first pass that has run for over [`LONG_FIRST_S`], nearly all of it the gate, settles what
//! it can on the tip it has: each check that passes keeps its result, and the tree its builds. If
//! the tip moves, only the checks that the newer commits touch are left. When those fit in a turn,
//! the next pass queues for the lease although it has lost only one.
//!
//! So a landing whose next recheck is known to need longer takes no turn. It goes on without
//! one, and lands in a pass that `staging` stands still for. A landing on the exact tip times its
//! passes to know this ([`Turns::measure`]). A landing by verdict times its checks, both on the
//! replay and on the `staging` commit it runs some of them on first ([`Turns::recheck_limit`]).
//! After a turn that was cut off, there is no other until a complete recheck has been timed and
//! was short enough. A landing by verdict gives up after losing [`MAX_FORGONE`] passes whose
//! rechecks need more than [`LONG_RECHECK_S`].
//!
//! A landing on the exact tip takes its first turn after one lost pass when that pass was short
//! enough to finish in a turn ([`Turns::fits`]). Nearly every package of Ignite depends on the
//! same few crates, so a commit to one of them sends every check back to be judged. From 8:00 to
//! 9:30 AM Pacific on 2026-12-23, three cloud landings lost 6 passes that way.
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
//! recheck, so that a turn holds the lease until the regression is filed. A landing on the exact
//! tip does the same with the checks it sets aside (see `super::set_aside`).
//!
//! A cloud landing needs no turn to have such a check answered for (see
//! `Landing::judge_on_staging`).
//!
//! The landing tree kept for a turn stays leased while the landing waits for the lease, unless
//! the landing is not next in the queue and another one on the machine waits for a tree (see
//! `super::kept_tree`). A landing that gave its tree up takes no turn before it has rechecked in
//! a tree again, because the turn would hold the lease for a cold build. For the same reason a
//! turn that has checks to run and no kept tree ends before they begin, and the pass goes on
//! without the lease ([`Turns::needs_kept_tree`]).
//!
//! A landing by verdict that keeps its tree and is first or second in the queue runs the checks of
//! its turn on the newest tip while it waits (see [`ahead`]).
//!
//! The turn ends, and the lease is free again, at its limit, when a check fails, when a build is
//! deferred until a reader of the checkout ends, when
//! no landing tree is free within [`TREE_WAIT_S`], and whenever the landing ends. A landing whose
//! turn ended without a push goes on as before it. It has another turn after losing as many
//! passes again, unless the turn was cut off at its limit (see above).

use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ignite_core::ids::{CheckName, Commit, TicketId};
use ignite_core::protocol::hub::{PROTECTED_S, ResultKey};
use ignite_core::protocol::leases::TURN_LIMIT_S;
use ignite_core::time::Timestamp;
use ignite_core::traits::Result;
use ignite_store::local::land_lost_passes;

use super::kept_tree::Kept;
use super::lease::{HeldLease, Pass, Queued, Want};
use super::possibly_fixed::Doubted;
use super::protection::Seen;
use super::replies::gave_up;
use super::stale::{Heeds, Stale};
use super::turn_cores::Marked;
use super::{Landing, Stop, line};
use crate::checks::GateRun;
use crate::server::Context;

/// The passes a landing loses before it takes a turn, unless [`Turns::lost_passes`] says fewer.
const LOST_PASSES: u32 = 2;

/// The passes after which a landing by verdict gives up. Most passes reuse the gate, so a
/// verdict landing can retry more often than a strict landing before giving up.
const MAX_PASSES: u32 = 20;

/// The passes a landing by verdict may lose that would have been its turn, had its recheck not
/// needed more than [`LONG_RECHECK_S`]. It then gives up, because [`MAX_PASSES`] of them could
/// take all day.
const MAX_FORGONE: u32 = 3;

/// The recheck, in seconds, above which a lost pass counts towards [`MAX_FORGONE`]. A landing
/// whose recheck is shorter goes on until [`MAX_PASSES`], with a turn or without.
const LONG_RECHECK_S: f64 = 15.0 * 60.0;

/// The first pass, in seconds from the start of the landing, after which one lost pass is enough
/// to queue for a turn that is known to be short enough.
const LONG_FIRST_S: f64 = 10.0 * 60.0;

/// How long a ticket's lost passes count for its next `ignite land`: long enough to resolve a
/// conflict in.
const REMEMBERED_S: f64 = 60.0 * 60.0;

/// The passes a landing loses before it takes a turn that is known to be short enough.
const LOST_PASSES_SHORT: u32 = 1;

/// How long a landing waits for a landing tree during its turn. Trees are held for minutes, and
/// waiting for one with the lease would stop every other landing for as long.
pub(super) const TREE_WAIT_S: f64 = 30.0;

/// How often the time a turn has lasted is read. Tests poll quickly, against a fake clock.
const POLL: Duration = if cfg!(test) {
    Duration::from_millis(1)
} else {
    Duration::from_secs(5)
};

/// How often a landing asks for the lease while it runs its checks ahead of its turn. The hub keeps
/// a free lease for the head of its queue, so a longer pause would leave the lease unused.
const ASK: Duration = if cfg!(test) {
    Duration::from_millis(1)
} else {
    Duration::from_secs(2)
};

/// The lease held for a turn.
struct Turn {
    lease: HeldLease,
    began: Timestamp,
    _cores: Option<Marked>,
}

/// Whether a pass may be the landing's turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Limit {
    /// A turn of [`TURN_LIMIT_S`] at most.
    Turn,
    /// No turn: the pass may have to run the whole gate.
    WholeGate,
    /// No turn: the checks it would run took this many seconds the last time, more than
    /// [`TURN_LIMIT_S`].
    TooLong(f64),
    /// No turn: the last one was cut off at [`TURN_LIMIT_S`], and no recheck has been timed since.
    CutOff,
}

/// How a pass whose turn waits for a protected landing asks for it (see [`Turns::deferred`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Asks {
    /// It joins the queue for the lease.
    Queues,
    /// It takes the lease only when that is free.
    IfFree,
}

/// How many times in a row a recheck may end after its checks were listed and before one began.
/// The next one then runs, so that a `staging` that moves during every listing cannot keep the
/// checks from ever running.
const MAX_SKIPPED: u32 = 2;

/// How long a pass of this landing took.
#[derive(Clone, Copy)]
struct Measured {
    seconds: f64,
    /// Whether it judged just the families that a turn judges. A pass that judged others too,
    /// as the first one does, is longer than a turn would be, so it never rules one out.
    same: bool,
}

/// The passes that a moved tip ended while a protected landing conflicted with them.
#[derive(Default)]
struct HeldUp {
    /// Whether the last pass was one.
    last: bool,
    /// How many of them had waited for the protected landing.
    waited: u32,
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
    /// The checks timed in this landing's rechecks, and what the next one still owes.
    owes: read::Owes,
    /// When the landing began, for one by verdict.
    landing_began: Option<Timestamp>,
    /// How many seconds the landing's first pass by verdict took, from its start.
    first_pass_s: f64,
    /// How many seconds the checks of [`Turns::fails_on_staging`] last ran on a `staging`
    /// commit.
    staging_s: f64,
    /// What the last complete recheck read, if its checks passed.
    read: Option<read::Read>,
    /// Passing replay verdicts preserved across consecutive passes of this landing.
    verdicts: std::collections::HashMap<CheckName, read::SavedVerdict>,
    /// The checks that count on any tip and passed in a run ahead of the turn, until the next pass
    /// begins.
    cleared_ahead: Vec<CheckName>,
    /// Whether a turn was cut off at its limit and no complete recheck has been timed since that
    /// may fit in one.
    outlasted: bool,
    /// The passes that would have been turns, had the recheck not needed more than
    /// [`LONG_RECHECK_S`].
    forgone: u32,
    /// The result keys of the checks that failed on an earlier pass's replay and on the
    /// `staging` commit under it, in a pass that was lost before they could be filed. The next
    /// passes run them on `staging` first (see `Landing::judge_on_staging`).
    pub(super) fails_on_staging: Vec<ResultKey>,
    /// Which checks the landing has compared again for a change inside their inputs.
    pub(super) doubted: Doubted,
    /// Whether a turn was cut off at its limit and no pass has completed since. The next one
    /// finds the checks that the turn finished in the result cache, so its time says nothing.
    cut_off: bool,
    /// What the next recheck does when `staging` moves, unless [`Turns::heeds`] rules that out.
    next_heeds: Option<Heeds>,
    /// Whether this landing has had a turn.
    had_turn: bool,
    /// The turn that this pass was due, or gave back before its checks, while a protected landing
    /// conflicted with it. It asks for the lease once nothing conflicts (see
    /// `Landing::past_protected`).
    pub(super) deferred: Option<Asks>,
    /// The rechecks in a row that ended after their listing, before a check began.
    skipped: u32,
    /// The turn, while the landing has one. Behind a lock so that the checks that run in it can
    /// end it as soon as one fails.
    turn: Mutex<Option<Turn>>,
    /// The lease that this pass took for its push, kept for the next one, which is a turn.
    kept_lease: Option<HeldLease>,
    /// The landing's place in the queue for the lease, kept from a pass that lost the tip while it
    /// waited to push, for the turn that the next one asks for.
    pub(super) place: Option<Queued>,
    /// The runs of checks ahead of the landing's turn (see [`ahead`]).
    ahead: ahead::Runs,
    pub(super) kept: Kept,
    /// How many seconds this landing has waited for protected ones (see `super::protection`).
    pub(super) waited_protected_s: f64,
    held_up: HeldUp,
    /// What this landing knows about the protected ones (see `super::protection`).
    pub(super) seen: Seen,
}

impl Turns {
    /// Whether the last measure of the checks says that the next pass cannot be a turn. The lease
    /// is then of no use to a landing whose pass is lost.
    fn long_pass(&self) -> bool {
        let long = |seconds: f64| seconds > TURN_LIMIT_S;
        self.outlasted
            || self.recheck_needs().is_some_and(long)
            || self.measured.is_some_and(|measured| long(measured.seconds))
    }

    /// Notes that this pass is lost to a moved tip while a protected landing still conflicts with
    /// it, and whether it `waited` for that landing first. The next pass then takes its turn only
    /// once nothing conflicts with it: before, it would hold the lease for nothing. A pass that
    /// waited does not count towards giving up. Each of those uses up some of [`PROTECTED_S`], so
    /// there cannot be many.
    pub(super) fn lost_to_protected(&mut self, waited: bool) {
        self.held_up.last = true;
        self.held_up.waited += u32::from(waited);
    }

    /// Notes that this pass gave its turn back before its checks began, to wait for a protected
    /// landing. It asks for the lease again after the wait. If it does not get it, the next pass
    /// that may be a turn is one.
    pub(super) fn turn_unused(&mut self) {
        self.still_due();
        self.deferred = Some(Asks::Queues);
    }

    /// Notes that this pass gave its turn back to a protected landing. If it is lost, the next
    /// pass that may be a turn is one.
    pub(super) fn still_due(&mut self) {
        self.since_turn = LOST_PASSES;
    }

    /// Why this pass ended when `staging` moved from `tip` to `now` while a failed check was
    /// compared with it. A failed check ends a turn before that comparison, so the lease of a
    /// pass that began as a turn did not keep the tip still.
    pub(super) fn moved_in_comparison(&self, tip: &Commit, now: &Commit) -> String {
        let (tip, now) = (super::short(tip), super::short(now));
        let ended = if self.since_turn == 0 && !self.has_turn() {
            " after a failed check had ended the turn"
        } else {
            ""
        };
        format!("the tip moved from {tip} to {now}{ended}")
    }

    /// Notes that this pass waited for a protected landing and begins its checks `now`, so that
    /// the wait is not measured as part of them.
    pub(super) fn checks_begin(&mut self, now: Timestamp) {
        self.began = Some(now);
    }

    /// How many of the `passes` begun count towards the most a landing may lose.
    pub(super) fn counted(&self, passes: u32) -> u32 {
        passes.saturating_sub(self.held_up.waited)
    }

    pub(super) fn has_turn(&self) -> bool {
        self.turn().is_some()
    }

    fn turn(&self) -> MutexGuard<'_, Option<Turn>> {
        self.turn.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether this landing has had no turn yet and its longest measured pass fits in one. It
    /// then takes its first turn after one lost pass.
    fn fits(&self) -> bool {
        !self.had_turn && self.longest_s > 0.0 && self.longest_s <= TURN_LIMIT_S
    }

    /// Whether this `ignite land` has begun no pass yet and the ticket's last one lost a pass.
    pub(super) fn waited_before(&self) -> bool {
        self.began.is_none() && self.passes > 0
    }

    /// How many seconds the checks that the next recheck runs on its replay take if they take as
    /// long as the last time.
    fn replay_needs(&self) -> Option<f64> {
        if self.answered() {
            Some(0.0)
        } else {
            self.owes.seconds().or(self.recheck_s)
        }
    }

    /// How many seconds the checks take that the next recheck first runs on the `staging` commit.
    fn staging_needs(&self) -> f64 {
        if self.fails_on_staging.is_empty() {
            0.0
        } else {
            self.staging_s
        }
    }

    /// [`Turns::replay_needs`] and [`Turns::staging_needs`] together.
    fn recheck_needs(&self) -> Option<f64> {
        self.replay_needs()
            .map(|seconds| seconds + self.staging_needs())
    }

    /// Whether the next recheck is known to fit in a turn.
    fn short_recheck(&self) -> bool {
        (self.answered() || !self.outlasted)
            && self.recheck_needs().is_some_and(|s| s <= TURN_LIMIT_S)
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
        self.next_heeds = None;
        self.skipped = 0;
        self.owes.only_first = self.recheck_s.is_none();
        self.read_again();
        self.owes.complete();
        if !std::mem::take(&mut self.cut_off) {
            self.recheck_s = Some(seconds);
            self.outlasted = false;
        }
    }

    /// What the recheck about to run does when `staging` moves. The one after a recheck that was
    /// ended for that runs to its end, so that every second one at least compiles all it needs
    /// and is timed. A check that an earlier pass found failing on `staging` was just run there,
    /// and its result on the replay then settles the landing wherever the tip is (see
    /// `Landing::judge_on_staging`).
    pub(super) fn heeds(&self) -> Heeds {
        if self.has_turn() || !self.fails_on_staging.is_empty() {
            return Heeds::Nothing;
        }
        self.next_heeds.unwrap_or(Heeds::Always)
    }

    /// Whether the recheck about to run compares its listed checks with the newest tip before the
    /// first of them begins, however short it has been so far.
    pub(super) fn may_skip(&self) -> bool {
        self.skipped < MAX_SKIPPED
    }

    /// Notes that this pass gave its recheck up because `staging` moved from `onto`, and says so as
    /// the reason the pass ended. The time its checks had run is the least that the ones it did not
    /// finish take, except in the first recheck (see [`Turns::recheck_limit`]). When they had not
    /// begun, the pass has built nothing, so it brings the landing no nearer to its turn: the turn
    /// would hold the lease for a cold build. When only the listing had run, the pass counts,
    /// because the listing may have built what the turn needs, but its time says nothing about the
    /// checks.
    pub(super) fn went_stale(&mut self, staging: &str, onto: &Commit, stale: &Stale) -> String {
        let (onto, tip) = (super::short(onto), super::short(&stale.tip));
        let Some(seconds) = stale.ran_s else {
            self.passes = self.passes.saturating_sub(1);
            self.since_turn = self.since_turn.saturating_sub(1);
            return format!(
                "{staging} moved from {onto} to {tip} before the recheck began, so nothing ran"
            );
        };
        self.forget_reads();
        if stale.only_listed {
            self.skipped += 1;
            if seconds <= TURN_LIMIT_S {
                return format!(
                    "{staging} moved from {onto} to {tip} and changed what the recheck reads, so \
                     none of its checks began after {seconds:.0} s of listing them"
                );
            }
        }
        self.next_heeds = Some(Heeds::BeforeItBegins);
        self.unfinished(seconds);
        self.owes.only_first = self.recheck_s.is_none() && !stale.only_listed;
        self.recheck_s = Some(self.recheck_s.unwrap_or(0.0).max(seconds));
        if stale.conflicts.is_some() {
            return format!(
                "{staging} moved from {onto} to {tip} after a conflicting tip had ended the \
                 recheck after {seconds:.0} s"
            );
        }
        format!(
            "{staging} moved from {onto} to {tip} and changed what the recheck reads, so it was \
             ended after {seconds:.0} s"
        )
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
        if self.counted(passes) >= MAX_PASSES {
            let why = format!(
                "gave up after {MAX_PASSES} passes: {staging} moved or refused the push every \
                 time (last: {last_cause})"
            );
            let next = "wait a minute, then run ignite land again";
            return Some(gave_up(&[line("failed", why), line("next", next)]));
        }
        if self.forgone < MAX_FORGONE {
            return None;
        }
        let mut lines = vec![line(
            "failed",
            format!(
                "gave up after {passes} passes: {staging} moved during every recheck, and one \
                 takes longer than {:.0} minutes, too long to hold the {staging} lease for \
                 (last: {last_cause})",
                LONG_RECHECK_S / 60.0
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
        Some(gave_up(&lines))
    }

    /// Whether the next pass of a landing by verdict may be a turn, by what its recheck needs. The
    /// first recheck of a landing also builds what no later one builds again, so when only that
    /// one has been timed, a long time says nothing about the next. It still counts when a check
    /// has to run on `staging` as well, which builds that commit too.
    pub(super) fn recheck_limit(&self) -> Limit {
        let first = self.owes.only_first && self.fails_on_staging.is_empty();
        let needs = self.recheck_needs();
        self.limit_for(needs.filter(|seconds| !first || *seconds <= TURN_LIMIT_S))
    }

    /// Whether a pass may be a turn when its checks are known to need `needed` seconds, if that
    /// is known at all.
    fn limit_for(&self, needed: Option<f64>) -> Limit {
        match needed {
            Some(seconds) if seconds > TURN_LIMIT_S => Limit::TooLong(seconds),
            _ if self.outlasted && !self.answered() => Limit::CutOff,
            _ => Limit::Turn,
        }
    }

    /// Whether the next pass is a turn if this one is lost, so that its landing tree is kept
    /// for it. Ask after [`Turns::note_recheck`].
    pub(super) fn keeps_tree(&self) -> bool {
        !self.has_turn() && self.since_turn >= self.lost_passes()
    }

    /// Ends the turn if the landing keeps no tree for the checks it is about to run. The next
    /// pass that may be a turn is one, in the tree of this pass.
    pub(super) fn needs_kept_tree(&mut self) {
        if self.has_turn() && !self.kept.is_some() {
            self.end();
            self.since_turn = LOST_PASSES;
        }
    }

    /// Keeps `lease`, taken for the push of a pass that found the tip moved, so that the next
    /// pass is this landing's turn. Frees it after a long recheck, which takes its turn by the
    /// rule of [`LOST_PASSES`], after a pass that was a turn, whose lease did not keep the tip
    /// still, and when the landing gave its tree up while it waited.
    pub(super) fn keep_lease(&mut self, lease: HeldLease) {
        let was_turn = self.since_turn == 0;
        if self.short_recheck() && !was_turn && !self.kept.gave_up() {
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
    ///
    /// A pass that ran no check at all shows that the results before it still hold, so the next
    /// one may be a turn, whatever an earlier pass took. On December 28, 2026 a landing lost three
    /// passes of 17 to 18 seconds that had nothing to run. Each was refused a turn because an
    /// earlier pass had taken 678 seconds.
    pub(super) fn measure(&mut self, ctx: &Context, gated: &GateRun, exact_tip: &[String]) {
        let Some(began) = self.began else { return };
        if gated.run.ran == 0 {
            self.cut_off = false;
            self.note_pass(ctx.clock.now().seconds_since(began), true);
            return;
        }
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
        self.note_pass(ctx.clock.now().seconds_since(began), same);
    }

    /// Notes that a complete pass took `seconds`, and whether it judged the `same` families as a
    /// turn does.
    fn note_pass(&mut self, seconds: f64, same: bool) {
        self.longest_s = self.longest_s.max(seconds);
        if same || !self.measured.is_some_and(|measured| measured.same) {
            self.measured = Some(Measured { seconds, same });
        }
        if same || seconds <= TURN_LIMIT_S {
            self.outlasted = false;
        }
    }

    /// Whether the next pass of a landing on the exact tip may be a turn, by its last measured
    /// pass over the families that a turn judges, and by the checks it first runs on `staging`.
    pub(super) fn limit(&self) -> Limit {
        let same = self.measured.filter(|measured| measured.same);
        let same = same.map(|measured| measured.seconds);
        if self.fails_on_staging.is_empty() {
            return self.limit_for(same);
        }
        self.limit_for(Some(same.unwrap_or(0.0) + self.staging_s))
    }

    /// Why a pass ended whose turn reached its limit before `work` was done.
    pub(super) fn over_limit(&mut self, work: &str) -> String {
        self.outlasted = true;
        self.cut_off = true;
        self.forget_reads();
        format!(
            "this landing's turn ended after {:.0} minutes, before its {work} did",
            TURN_LIMIT_S / 60.0
        )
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

    /// The lease for the push: the turn's, or one taken now. The inner `Err` says why the pass is
    /// lost instead: another landing has taken the lease over, or `staging` has moved from the
    /// pass's tip while this one waited. It leaves the queue for that only when it would not keep
    /// the lease for its next pass ([`Turns::long_pass`]). Otherwise its pass ends once it is near
    /// the front, and it keeps its place, so that the next pass builds while it waits for its turn
    /// (see [`ahead`]). A lease that the hub never granted was
    /// not lost when another landing turns out to have it: the landing goes back to the queue with
    /// its pass, which still counts if the tip has not moved once it gets the lease.
    ///
    /// `commit` is what the landing is about to push onto `tip`, and the repository that holds it.
    /// While it conflicts with a protected landing, this one waits without the lease (see
    /// `super::protection`).
    pub(super) fn push_lease(
        &self,
        ctx: &Context,
        holder: &str,
        ticket: &TicketId,
        (repo, head, tip): (&Path, &Commit, &Commit),
        turns: &mut Turns,
    ) -> Result<std::result::Result<HeldLease, String>> {
        let staging = &ctx.config.repository.staging;
        let taken_over = || {
            Ok(Err(format!(
                "the {staging} lease was lost to another landing"
            )))
        };
        let commit = (repo, head, tip);
        // With a turn this is the last request before the push, so it is always sent.
        let asks = turns.has_turn() || !turns.seen.just_clear(head, ctx.clock.now());
        if asks && let Some(lost) = self.wait_for_protected(ctx, ticket, commit, turns)? {
            return Ok(Err(lost));
        }
        let turn = turns.turn().take();
        if let Some(turn) = turn {
            if turn.lease.still_held() {
                return Ok(Ok(turn.lease));
            }
            if !turn.lease.assumed() {
                return taken_over();
            }
        }
        let long = turns.long_pass();
        let ends = long || turns.may_build_ahead();
        let mut pass = ends.then(|| Pass::on(tip, ctx.clock.now(), long));
        loop {
            let (lost, want) = (turns.passes - 1, Want::Push(pass.as_mut()));
            let Some(lease) = self.acquire(ctx, holder, ticket, lost, turns, want)? else {
                return match pass.and_then(|pass| pass.ended) {
                    Some(moved) => Ok(Err(moved)),
                    None => taken_over(),
                };
            };
            if !lease.still_held() {
                if lease.assumed() {
                    continue;
                }
                return taken_over();
            }
            // Another landing may have become the protected one while this one queued.
            if turns.waited_protected_s >= PROTECTED_S
                || !matches!(
                    Self::conflicts_with_protected(ctx, ticket, repo, head, &mut turns.seen),
                    Ok(Some(_))
                )
            {
                return Ok(Ok(lease));
            }
            drop(lease);
            if let Some(lost) = self.wait_for_protected(ctx, ticket, commit, turns)? {
                return Ok(Err(lost));
            }
        }
    }
}

pub(super) mod ahead;
mod begin;
mod limited;
pub(in crate::land) mod read;
pub(super) use limited::AtLimit;
#[cfg(test)]
mod tests;
