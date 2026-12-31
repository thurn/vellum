//! Ending a replay's recheck early when a moved `staging` tip has made it useless.
//!
//! A landing by verdict rechecks its replay without the `staging` lease, except in its turn (see
//! `super::turn`). When another landing moves the tip meanwhile, the pass is lost, but it used to
//! find that out only when it took the lease for its push. From 8:04 PM to 10:13 PM Pacific on
//! 2026-12-25, 38 of 41 passes that ended without landing had lost the tip, and rechecks spent
//! nearly three hours of that window compiling, much of it for tips that were already old.
//!
//! So while a recheck runs, a thread compares the tip with the commit the change was replayed
//! onto. A confirmed conflict with the original branch ends even a short recheck or one
//! whose passes count on any tip. A clean replay by itself never ends a check. The watcher
//! only discards work for changed inputs once both of these hold:
//!
//! - The commits since that commit touch a file that one of the recheck's checks reads. The next
//!   pass has to run such a check again whatever this pass finds. When they touch none, the next
//!   pass answers every check from this one's results, so the recheck goes on.
//! - The recheck has run for longer than [`TURN_LIMIT_S`]. A shorter one is left to finish,
//!   because its time is what lets the landing take its turn for the next pass. A longer one
//!   gets no turn anyway.
//!
//! The time does not matter while no check has begun. A recheck whose checks are listed compares
//! what they read with the newest tip, and begins none of them when a commit since has changed it:
//! the next pass would run them again. A recheck that runs to its end once begun makes this comparison too. After two such restarts in a row
//! the checks run anyway ([`super::turn::Turns::may_skip`]).
//!
//! None of this holds for a check that the gate left to the replay because it could not judge it at
//! its older base. The landing drops such a check once it passes on any replay, so a recheck of
//! only those ignores tip moves even while waiting for a tree ([`super::by_verdict`]'s `Recheck::counts_on_any_tip`),
//! and the next pass only pushes. They used to be ended like the others. On December 27, 2026,
//! while a card reached `staging` every few minutes, one landing lost seven passes, five of them
//! with such a recheck ended or cut off, before one finished and found that the check failed on
//! `staging` too.
//!
//! A recheck that owes a switched-off check of its ticket, or a repair, is not ended once it has
//! begun, not even after its listing ([`super::by_verdict`]'s `Recheck::finishes`). Listing such a
//! check builds its program, for minutes. On December 30, 2026 a landing that held two of them
//! built that program 11 times from 5:22 to 6:19 PM Pacific. Most of its passes were ended after
//! the build, because `staging` had changed what one of the two reads. That threw away the pass of
//! the other, and left no measure of the build, so an older and longer one ruled out a turn.
//!
//! What had passed stays in the result cache, and Cargo keeps the crates it had compiled. The
//! pass after one that ended so runs to its end (see [`super::turn::Turns::heeds`]), so
//! that a `staging` that moves all the time cannot stop the same long compile again and again.

use std::collections::{BTreeMap, HashSet};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::thread;
use std::time::Duration;

use ignite_core::ids::Commit;
use ignite_core::protocol::leases::TURN_LIMIT_S;
use ignite_core::time::Timestamp;
use ignite_core::traits::Rebase;

use super::env::CheckVerdict;
use super::watch::Replay;
use crate::checks::CheckRun;
use crate::checks::reach::Side;
use crate::server::Context;
use crate::steps::{self, Activity};

/// How often the watcher reads the tip. Tests poll quickly, against a fake clock.
const POLL: Duration = if cfg!(test) {
    Duration::from_millis(1)
} else {
    Duration::from_secs(10)
};

/// Every this many reads, the watcher fetches the tip from the remote instead of reading this
/// checkout's last fetch.
const FETCH_EVERY: u32 = 3;

/// Whether an edit of the paths `landed` changes any of `read`, the files and directories that
/// checks read.
pub(super) fn touches(landed: &[String], read: &HashSet<String>) -> bool {
    // A deleted file counts only for a check that reads a directory above it: this may leave a
    // useless recheck running, but never ends a useful one.
    let edited = landed.iter().map(String::as_str).collect();
    Side::new(landed, &edited).touches(read.iter().map(String::as_str))
}

/// How a recheck heeds a `staging` that moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Heeds {
    /// Not at all: the landing holds the lease, or what the checks find counts wherever the tip
    /// is.
    Nothing,
    /// It does not begin once the tip has moved, and it runs to its end once a check has begun.
    BeforeItBegins,
    /// It does not begin once the tip has moved, and ends when a move makes it useless.
    Always,
}

/// Why a recheck gave no result: `staging` moved.
pub(super) struct Stale {
    pub tip: Commit,
    /// A conflict ends the landing instead of starting another pass, unless the newest tip no
    /// longer conflicts (see [`super::Landing::confirmed`]).
    pub conflicts: Option<Vec<String>>,
    /// How long its checks had run, or `None` when the tip had moved before they began.
    pub ran_s: Option<f64>,
    /// Whether the checks were only listed, and none of them had begun.
    pub only_listed: bool,
    /// Any check verdicts that finished before the recheck was ended, kept for the next pass.
    pub verdicts: Vec<CheckVerdict>,
    /// The run of the switched-off checks that the ticket holds, which comes before the others,
    /// and the seconds it took. Its passes are kept for the next pass too.
    pub held: (CheckRun, f64),
}

impl Stale {
    pub(super) fn before_checks(tip: Commit) -> Self {
        Self {
            tip,
            conflicts: None,
            ran_s: None,
            only_listed: false,
            verdicts: Vec::new(),
            held: (CheckRun::default(), 0.0),
        }
    }
}

/// Active per-check input sets for currently running families or held runs.
#[derive(Default)]
struct ActiveChecks {
    next_id: u64,
    ever_scoped: bool,
    scopes: BTreeMap<u64, Vec<HashSet<String>>>,
}

/// Keeps a family's or held run's checks registered as in-flight in [`ReadPaths`] until the run
/// finishes, so that commits touching an already-finished family do not abort another still
/// compiling.
pub struct ActiveReads<'a> {
    reads: &'a ReadPaths,
    id: u64,
}

impl ActiveReads<'_> {
    /// Registers one check's known input paths in this active scope and in the recheck's
    /// cumulative read set.
    pub fn add_check<'a>(&self, paths: impl Iterator<Item = &'a str>) {
        let mut check_paths = HashSet::new();
        {
            let mut known = self
                .reads
                .paths
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            for path in paths {
                if !known.contains(path) {
                    known.insert(path.to_owned());
                }
                check_paths.insert(path.to_owned());
            }
        }
        let mut active = self
            .reads
            .active
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(entries) = active.scopes.get_mut(&self.id) {
            entries.push(check_paths);
        }
    }

    /// Checks whether `staging` has already changed what the checks registered so far read.
    pub(crate) fn obsolete(&self, ctx: &Context) -> bool {
        self.reads.obsolete(ctx)
    }
}

impl Drop for ActiveReads<'_> {
    fn drop(&mut self) {
        let mut active = self
            .reads
            .active
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        active.scopes.remove(&self.id);
    }
}

/// The files and directories that the checks of a recheck read, which the gate adds as it lists
/// them.
#[derive(Default)]
pub struct ReadPaths {
    paths: Mutex<HashSet<String>>,
    /// Per-check inputs of currently in-flight scopes, cleared when each scope finishes.
    active: Mutex<ActiveChecks>,
    /// The replay base and start time, present only for a recheck that can end early.
    replay: Option<(Commit, Timestamp, Arc<Replay>)>,
    /// Whether the recheck may end after a check has begun, once it is long enough.
    ends_begun: bool,
    /// Whether it may end before the first check begins, however short it is.
    skips: bool,
    /// Whether a check may have begun. Locked while that is decided, because the families are
    /// listed side by side.
    begun: Mutex<bool>,
    /// The last tip compared and its edits since the replay base.
    seen: Mutex<Option<(Commit, Vec<String>)>>,
    activity: Option<Arc<Activity>>,
    /// Why the recheck ended. The caller adds the duration and completed verdicts.
    stopped: OnceLock<Stale>,
}

impl ReadPaths {
    /// Opens an active scope for one family or held run. Dropping the returned guard marks its
    /// checks finished so unrelated commits touching them no longer abort other in-flight work.
    pub fn scope(&self) -> ActiveReads<'_> {
        let mut active = self.active.lock().unwrap_or_else(PoisonError::into_inner);
        let id = active.next_id;
        active.next_id += 1;
        active.ever_scoped = true;
        active.scopes.insert(id, Vec::new());
        ActiveReads { reads: self, id }
    }

    /// Adds the `paths` that a check reads. The empty path is the repository's root, for a check
    /// that may read anything.
    pub fn add<'a>(&self, paths: impl Iterator<Item = &'a str>) {
        let mut known = self.paths.lock().unwrap_or_else(PoisonError::into_inner);
        for path in paths {
            if !known.contains(path) {
                known.insert(path.to_owned());
            }
        }
    }

    /// The paths added so far.
    pub(super) fn take(&self) -> HashSet<String> {
        std::mem::take(&mut self.paths.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// Whether `landed` invalidates the recheck. Before any check begins (`unbegun`), touching
    /// any active check's inputs restarts before spending build time. Once checks are in flight,
    /// the recheck ends only when every active check is touched so that untouched checks can
    /// finish and have their verdicts reused on the next pass.
    fn touched_by(&self, landed: &[String], unbegun: bool) -> bool {
        let edited = landed.iter().map(String::as_str).collect();
        let side = Side::new(landed, &edited);
        let active = self.active.lock().unwrap_or_else(PoisonError::into_inner);
        if active.ever_scoped {
            let mut checks = active.scopes.values().flatten().peekable();
            if checks.peek().is_none() {
                return false;
            }
            return if unbegun {
                checks.any(|paths| side.touches(paths.iter().map(String::as_str)))
            } else {
                checks.all(|paths| side.touches(paths.iter().map(String::as_str)))
            };
        }
        drop(active);
        let known = self.paths.lock().unwrap_or_else(PoisonError::into_inner);
        side.touches(known.iter().map(String::as_str))
    }

    /// Whether the checks just listed, whose inputs were added, must not begin because `staging`
    /// has changed what they read. The watcher could not see their inputs until now, and its next
    /// look may be seconds away. While no check has begun this reads the newest tip and asks no
    /// minimum time. After that the rule of the watcher holds.
    pub(crate) fn obsolete(&self, ctx: &Context) -> bool {
        let fetch = self.skips && !*self.begun.lock().unwrap_or_else(PoisonError::into_inner);
        // Do Git work before taking the listing lock. A concurrent family may have
        // begun by the time we decide whether the input change warrants a restart.
        let tip = self.probe(ctx, fetch);
        let mut begun = self.begun.lock().unwrap_or_else(PoisonError::into_inner);
        let ends = self.check(ctx, tip, self.skips && !*begun);
        // A family with no selected check begins nothing.
        let reads = self.paths.lock().unwrap_or_else(PoisonError::into_inner);
        *begun |= !ends && !reads.is_empty();
        ends
    }
}

/// Runs `recheck` on a replay onto `onto`. When the tip makes it obsolete, returns that tip,
/// whether no check had begun, and the partial result so completed verdicts can be preserved.
/// Without an activity we can still skip work before dispatch, but cannot interrupt running
/// commands.
pub(super) fn unless_stale<T>(
    ctx: &Context,
    onto: &Commit,
    source: &Arc<Replay>,
    heeds: Heeds,
    skips: bool,
    recheck: impl FnOnce(&ReadPaths) -> T,
) -> Result<T, (Stale, T)> {
    let reads = ReadPaths {
        replay: Some((onto.clone(), ctx.clock.now(), source.clone())),
        ends_begun: heeds == Heeds::Always,
        skips: skips && heeds != Heeds::Nothing,
        activity: steps::current(),
        ..ReadPaths::default()
    };
    let result = if reads.activity.is_some() {
        let (done, ended) = mpsc::channel::<()>();
        thread::scope(|scope| {
            let inputs = &reads;
            scope.spawn(move || inputs.poll(ctx, &ended));
            let result = recheck(&reads);
            drop(done);
            result
        })
    } else {
        recheck(&reads)
    };
    // Someone else's stop that arrived meanwhile stays, and the landing answers as stopped.
    if let Some(stale) = reads.stopped.into_inner()
        && reads
            .activity
            .is_none_or(|activity| activity.withdraw_own_stop())
    {
        return Err((stale, result));
    }
    Ok(result)
}

impl ReadPaths {
    fn poll(&self, ctx: &Context, ended: &Receiver<()>) {
        let fetch_every = if cfg!(test) { 1 } else { FETCH_EVERY };
        let mut count = 0;
        while matches!(ended.recv_timeout(POLL), Err(RecvTimeoutError::Timeout)) {
            count += 1;
            let tip = self.probe(ctx, count % fetch_every == 0);
            if self.check(ctx, tip, false) {
                return;
            }
        }
    }

    /// One tip read serves both the conflict probe and the existing input comparison.
    /// Git errors leave the ordinary push-time checks in force.
    fn probe(&self, ctx: &Context, fetch: bool) -> Option<Commit> {
        let (onto, _, source) = self.replay.as_ref()?;
        if self.ending() {
            return None;
        }
        let staging = &ctx.config.repository.staging;
        let tip = if fetch {
            ctx.git.tip(staging)
        } else {
            ctx.git.known_tip(staging)
        }
        .ok()
        .filter(|now| now != onto)?;
        if let Ok(Rebase::Conflict { files }) = source.onto(ctx, &tip) {
            // `staging` may have moved on since the last fetch.
            if !fetch {
                return self.probe(ctx, true);
            }
            self.stop(staging, tip, false, Some(files));
            return None;
        }
        Some(tip)
    }

    fn ending(&self) -> bool {
        self.stopped.get().is_some() || self.activity.as_ref().is_some_and(|a| a.stop_requested())
    }

    fn check(&self, ctx: &Context, tip: Option<Commit>, unbegun: bool) -> bool {
        if self.ending() {
            return true;
        }
        let (Some(now), Some((onto, began, _))) = (tip, &self.replay) else {
            return false;
        };
        let long = ctx.clock.now().seconds_since(*began) > TURN_LIMIT_S;
        if !(unbegun || self.ends_begun && long) {
            return false;
        }
        let mut seen = self.seen.lock().unwrap_or_else(PoisonError::into_inner);
        if seen.as_ref().is_none_or(|(tip, _)| *tip != now) {
            let Ok(landed) = ctx.git.changed(onto, &now) else {
                return false;
            };
            *seen = Some((now, landed));
        }
        // Ask again for a tip already seen, because the gate may have listed more checks.
        let Some((tip, landed)) = seen.as_ref() else {
            return false;
        };
        if !self.touched_by(landed, unbegun) {
            return false;
        }
        self.stop(&ctx.config.repository.staging, tip.clone(), unbegun, None);
        true
    }

    fn stop(&self, staging: &str, tip: Commit, only_listed: bool, conflicts: Option<Vec<String>>) {
        if let Some(activity) = &self.activity {
            if !activity.stop_itself() {
                return;
            }
            let why = if conflicts.is_some() {
                "conflicts with this change"
            } else {
                "changed what it reads"
            };
            activity.set_step(&format!(
                "ending the recheck: {staging} {} {why}",
                super::short(&tip)
            ));
        }
        let _ = self.stopped.set(Stale {
            tip,
            conflicts,
            ran_s: None,
            only_listed,
            verdicts: Vec::new(),
            held: (CheckRun::default(), 0.0),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn landed_paths_touch_the_files_and_directories_a_recheck_reads() {
        let reads = ReadPaths::default();
        let touched = |path: &str| reads.touched_by(&[path.to_owned()], false);
        assert!(!touched("kernel/src/lib.rs"));
        reads.add(["kernel/src", "Cargo.lock"].into_iter());
        assert!(touched("kernel/src/lib.rs"));
        assert!(touched("Cargo.lock"));
        assert!(!touched("docs/guide.md"));
        // A check whose reads are unknown reads the root.
        reads.add([""].into_iter());
        assert!(touched("docs/guide.md"));
    }

    #[test]
    fn unrelated_set_commit_does_not_abort_untouched_in_flight_check() {
        let reads = ReadPaths::default();
        let scope_a = reads.scope();
        scope_a.add_check(["cards/set_a", "crates/core"].into_iter());
        scope_a.add_check(["cards/set_b", "crates/core"].into_iter());
        // An edit to set_b alone leaves set_a untouched, so an in-flight recheck continues.
        assert!(!reads.touched_by(&["cards/set_b/card.rs".to_owned()], false));
        // Before checks begin, touching either check restarts before running it.
        assert!(reads.touched_by(&["cards/set_b/card.rs".to_owned()], true));
        // A shared crate edit touches every in-flight check, so the recheck ends.
        assert!(reads.touched_by(&["crates/core/lib.rs".to_owned()], false));
        // Once a scope finishes, its inputs no longer abort another in-flight scope.
        let scope_b = reads.scope();
        scope_b.add_check(["crates/rules"].into_iter());
        drop(scope_a);
        assert!(!reads.touched_by(&["cards/set_a/card.rs".to_owned()], false));
        assert!(reads.touched_by(&["crates/rules/lib.rs".to_owned()], false));
    }
}
