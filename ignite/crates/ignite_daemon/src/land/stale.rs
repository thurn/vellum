//! Ending a replay's recheck early when a moved `staging` tip has made it useless.
//!
//! A landing by verdict rechecks its replay without the `staging` lease, except in its turn (see
//! `super::turn`). When another landing moves the tip meanwhile, the pass is lost, but it used to
//! find that out only when it took the lease for its push. From 8:04 PM to 10:13 PM Pacific on
//! 2026-12-25, 38 of 41 passes that ended without landing had lost the tip, and rechecks spent
//! nearly three hours of that window compiling, much of it for tips that were already old.
//!
//! So while a recheck runs, a thread compares the tip with the commit the change was replayed
//! onto. It ends the recheck's commands once both of these hold:
//!
//! - The commits since that commit touch a file that one of the recheck's checks reads. The next
//!   pass has to run such a check again whatever this pass finds. When they touch none, the next
//!   pass answers every check from this one's results, so the recheck goes on.
//! - The recheck has run for longer than [`TURN_LIMIT_S`]. A shorter one is left to finish,
//!   because its time is what lets the landing take its turn for the next pass. A longer one
//!   gets no turn anyway.
//!
//! What had passed stays in the result cache, and Cargo keeps the crates it had compiled. The
//! pass after one that ended so runs to its end (see [`super::turn::Turns::heeds`]), so
//! that a `staging` that moves all the time cannot stop the same long compile again and again.

use std::collections::HashSet;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use ignite_core::ids::Commit;
use ignite_core::protocol::leases::TURN_LIMIT_S;
use ignite_core::time::Timestamp;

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

/// How a recheck heeds a `staging` that moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Heeds {
    /// Not at all: the landing holds the lease, or what the checks find counts wherever the tip
    /// is.
    Nothing,
    /// It does not begin once the tip has moved, and it runs to its end once begun.
    BeforeItBegins,
    /// It does not begin once the tip has moved, and ends when a move makes it useless.
    Always,
}

/// Why a recheck gave no result: `staging` moved.
pub(super) struct Stale {
    pub tip: Commit,
    /// How long its checks had run, or `None` when the tip had moved before they began.
    pub ran_s: Option<f64>,
}

/// The files and directories that the checks of a recheck read, which the gate adds as it lists
/// them.
#[derive(Default)]
pub struct ReadPaths(Mutex<HashSet<String>>);

impl ReadPaths {
    /// Adds the `paths` that a check reads. The empty path is the repository's root, for a check
    /// that may read anything.
    pub fn add<'a>(&self, paths: impl Iterator<Item = &'a str>) {
        let mut known = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        for path in paths {
            if !known.contains(path) {
                known.insert(path.to_owned());
            }
        }
    }

    /// Whether any check added so far reads one of the edited paths `landed`.
    fn touched_by(&self, landed: &[String]) -> bool {
        // A deleted file counts only for a check that reads a directory above it: this may leave
        // a useless recheck running, but never ends a useful one.
        let edited = landed.iter().map(String::as_str).collect();
        let known = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        Side::new(landed, &edited).touches(known.iter().map(String::as_str))
    }
}

/// Runs `recheck` of a change replayed onto `onto`, whose checks read `reads`. `Err` holds the new
/// tip when the recheck was ended for it, and then nothing `recheck` returned counts. Work that
/// no activity runs cannot be stopped, so it is not watched.
pub(super) fn unless_stale<T>(
    ctx: &Context,
    onto: &Commit,
    reads: &ReadPaths,
    recheck: impl FnOnce() -> T,
) -> Result<T, Commit> {
    let Some(activity) = steps::current() else {
        return Ok(recheck());
    };
    let found = Mutex::new(None);
    let (done, ended) = mpsc::channel::<()>();
    let began = ctx.clock.now();
    let (watched, slot) = (&*activity, &found);
    let result = thread::scope(|scope| {
        scope.spawn(move || {
            if let Some(tip) = watch(ctx, (onto, began), reads, watched, &ended) {
                *slot.lock().unwrap_or_else(PoisonError::into_inner) = Some(tip);
            }
        });
        let result = recheck();
        drop(done);
        result
    });
    let found = found.into_inner().unwrap_or_else(PoisonError::into_inner);
    // Someone else's stop that arrived meanwhile stays, and the landing answers as stopped.
    match found {
        Some(tip) if activity.withdraw_own_stop() => Err(tip),
        _ => Ok(result),
    }
}

/// Until `ended` says that the recheck, which `began` on a replay onto `onto`, is over, looks for a tip that makes it useless. Stops
/// `activity` and returns the tip when there is one.
fn watch(
    ctx: &Context,
    (onto, began): (&Commit, Timestamp),
    reads: &ReadPaths,
    activity: &Activity,
    ended: &Receiver<()>,
) -> Option<Commit> {
    let staging = &ctx.config.repository.staging;
    let fetch_every = if cfg!(test) { 1 } else { FETCH_EVERY };
    let mut count = 0;
    // The last tip read, with the paths edited since `onto`.
    let mut seen: Option<(Commit, Vec<String>)> = None;
    while matches!(ended.recv_timeout(POLL), Err(RecvTimeoutError::Timeout)) {
        if activity.stop_requested() {
            return None;
        }
        if ctx.clock.now().seconds_since(began) <= TURN_LIMIT_S {
            continue;
        }
        count += 1;
        let now = if count % fetch_every == 0 {
            ctx.git.tip(staging)
        } else {
            ctx.git.known_tip(staging)
        };
        let Some(now) = now.ok().filter(|now| now != onto) else {
            continue;
        };
        if seen.as_ref().is_none_or(|(tip, _)| *tip != now) {
            let Ok(landed) = ctx.git.changed(onto, &now) else {
                continue;
            };
            seen = Some((now, landed));
        }
        // Asked again for a tip already seen, because the gate may have listed more checks.
        if let Some((tip, landed)) = &seen
            && reads.touched_by(landed)
        {
            if !activity.stop_itself() {
                return None;
            }
            activity.set_step(&format!(
                "ending the recheck: {staging} moved to {} and changed what it reads",
                super::short(tip)
            ));
            return Some(tip.clone());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn landed_paths_touch_the_files_and_directories_a_recheck_reads() {
        let reads = ReadPaths::default();
        let touched = |path: &str| reads.touched_by(&[path.to_owned()]);
        assert!(!touched("kernel/src/lib.rs"));
        reads.add(["kernel/src", "Cargo.lock"].into_iter());
        assert!(touched("kernel/src/lib.rs"));
        assert!(touched("Cargo.lock"));
        assert!(!touched("docs/guide.md"));
        // A check whose reads are unknown reads the root.
        reads.add([""].into_iter());
        assert!(touched("docs/guide.md"));
    }
}
