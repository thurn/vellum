//! Ending a landing's gate early when the moved `staging` tip settles the landing already.
//!
//! On 2026-12-08 a landing kept running a check for 28 minutes after another landing had put a
//! patch-equivalent commit on `staging`, and only its push loop then found nothing left to land.
//! Meanwhile the regression the change repaired stayed open and blocked other work.
//!
//! From 2026-12-08 to 2026-12-09, ten landings on two machines ran about 140 T instructions of
//! gate and then stopped at `conflict rebasing onto staging`. About 81 T of that ran after the
//! commit that caused the conflict had landed: the landing rebased, gated, and only looked at the
//! tip again once the gate had passed. Each worker then resolved the conflict and gated again.
//!
//! While a landing runs its gate, a thread reads the `staging` tip every [`POLL`], from the
//! remote every [`FETCH_EVERY`] reads and from this checkout's last fetch
//! ([`ignite_core::traits::Git::known_tip`]) in between. Each time the tip has moved, it replays
//! the change onto the new tip in Git's object database (`git merge-tree`, no checkout), which
//! drops each commit that becomes empty. Two results end the gate's commands with
//! [`crate::steps::Activity::stop_itself`], so the families not started never start and what
//! already passed stays in the result cache:
//!
//! - The replay leaves no commit: the change is already on `staging`, and the landing answers
//!   that there is nothing to land.
//! - The replay conflicts: the landing answers with the conflict, as its own rebase would after
//!   the gate.
//!
//! A replay that still holds changes or fails keeps the gate running, unless the new tip commits
//! another gate policy, which the landing may not push under (see [`super::frozen`]). A tip
//! already replayed onto is not replayed or read again.
//!
//! Every [`FROZEN_EVERY`] reads (once a minute) the watcher also asks whether an emergency
//! declared since the landing began refuses it, and ends the gate the same way when one does
//! (see [`super::frozen`]). Before, such a gate ran to the end and was refused at the push.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use ignite_core::ids::Commit;
use ignite_core::traits::Rebase;

use super::Stop;
use super::frozen::policy_changed;
use super::replies::{conflict, nothing_to_land};
use crate::server::Context;
use crate::steps::{self, Activity};

/// How often the gate's watcher reads the tip. Reading the fetched tip is cheap, and a replay
/// runs only after the tip moves. Tests poll quickly so that a held gate ends at once.
const POLL: Duration = if cfg!(test) {
    Duration::from_millis(1)
} else {
    Duration::from_secs(10)
};

/// Every this many reads, the watcher fetches the tip from the remote (every 30 s), so a commit
/// that another machine landed is seen even when nothing on this machine fetches meanwhile.
const FETCH_EVERY: u32 = 3;

/// Every this many reads, the watcher asks whether an emergency refuses the landing (every
/// 60 s). Each ask is one request to the hub, and a gate ended a minute late wastes little.
const FROZEN_EVERY: u32 = 6;

/// Asked while the gate runs: the refusal of an emergency in force that refuses the landing.
pub(super) type Frozen<'a> = &'a (dyn Fn() -> Option<Stop> + Sync);

/// Why the watcher ended a gate.
#[derive(Debug)]
pub(super) enum Settled {
    /// `staging` holds every change of the landing.
    Holds,
    /// The landing's commits conflict with `tip` in `files`.
    Conflicts { tip: Commit, files: Vec<String> },
    /// The new tip commits another gate policy.
    PolicyChanged,
    /// An emergency declared while the gate ran refuses the landing; this is its reply.
    Frozen(Stop),
}

impl Settled {
    /// The landing's reply: the same as a rebase that finds the change on `staging` or
    /// conflicts.
    #[allow(clippy::unnecessary_box_returns)]
    pub(super) fn reply(self, ctx: &Context) -> Stop {
        match self {
            Settled::Holds => nothing_to_land(&ctx.config.repository.staging),
            Settled::Conflicts { tip, files } => conflict(ctx, &tip, &files),
            Settled::PolicyChanged => policy_changed(),
            Settled::Frozen(refusal) => refusal,
        }
    }
}

/// The ticket branch as it was gated. Both the gate and its rechecks must replay this
/// original head, since replaying a previous merge can hide a conflict or invent one.
/// The watcher, parallel family listings and the next pass share the last Git result.
pub(super) struct Replay {
    repo: PathBuf,
    head: Commit,
    last: Mutex<Option<(Commit, Rebase)>>,
}

impl Replay {
    pub(super) fn new(repo: &Path, head: &Commit) -> Arc<Self> {
        Arc::new(Self {
            repo: repo.to_owned(),
            head: head.clone(),
            last: Mutex::new(None),
        })
    }

    pub(super) fn onto(&self, ctx: &Context, tip: &Commit) -> ignite_core::traits::Result<Rebase> {
        // Only probes for this landing serialize. A failed probe leaves the push path
        // free to try again.
        let mut last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((seen, result)) = &*last
            && seen == tip
        {
            return Ok(result.clone());
        }
        let result = ctx.git.replay(&self.repo, &self.head, tip)?;
        *last = Some((tip.clone(), result.clone()));
        Ok(result)
    }
}

/// Runs `gate` while watching `staging` for a tip that holds or conflicts with
/// the ticket branch. The landing already checked `tip`. Once a minute, `frozen` checks
/// whether an emergency refuses the landing. `Err` when the watcher found such a tip, a tip that commits another gate
/// policy, or such an emergency and ended the gate,
/// with what the gate returned, which says what it finished before that.
/// Work that no activity runs, which cannot be stopped, runs `gate` unwatched.
pub(super) fn unless_settled<T>(
    ctx: &Context,
    source: &Replay,
    tip: &Commit,
    frozen: Frozen<'_>,
    gate: impl FnOnce() -> T,
) -> Result<T, (Settled, T)> {
    let Some(activity) = steps::current() else {
        return Ok(gate());
    };
    // A restart into a new build waits for the gate to end before it stops the landing.
    let gate_mark = activity.enter_gate();
    let found = Mutex::new(None);
    let (done, ended) = mpsc::channel::<()>();
    let (watched, slot) = (&*activity, &found);
    let result = thread::scope(|scope| {
        scope.spawn(move || {
            let eyes = Watcher {
                ctx,
                source,
                frozen,
                activity: watched,
                found: slot,
            };
            eyes.watch(tip.clone(), &ended);
        });
        let result = gate();
        drop(done);
        result
    });
    drop(gate_mark);
    let found = found
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    // Someone else's stop that arrived meanwhile stays, and the landing answers as stopped.
    match found {
        Some(settled) if activity.withdraw_own_stop() => Err((settled, result)),
        _ => Ok(result),
    }
}

/// What the watcher thread watches for, and where it says what it found.
struct Watcher<'a> {
    ctx: &'a Context,
    source: &'a Replay,
    frozen: Frozen<'a>,
    activity: &'a Activity,
    found: &'a Mutex<Option<Settled>>,
}

impl Watcher<'_> {
    /// Until `ended` says the gate is over, replays `head` onto each new tip and asks about an
    /// emergency every [`FROZEN_EVERY`] reads, and stops `activity` when a replay is empty or
    /// conflicts, a new tip changes the gate policy or an emergency refuses the landing,
    /// recording why in `found`.
    fn watch(&self, mut seen: Commit, ended: &Receiver<()>) {
        let ctx = self.ctx;
        let staging = &ctx.config.repository.staging;
        let fetch_every = if cfg!(test) { 1 } else { FETCH_EVERY };
        let frozen_every = if cfg!(test) { 1 } else { FROZEN_EVERY };
        let mut reads = 0;
        loop {
            if !matches!(ended.recv_timeout(POLL), Err(RecvTimeoutError::Timeout)) {
                return;
            }
            if self.activity.stop_requested() {
                return;
            }
            reads += 1;
            if reads % frozen_every == 0
                && let Some(refusal) = (self.frozen)()
            {
                self.settle(
                    Settled::Frozen(refusal),
                    "ending the gate: an emergency refuses this landing",
                );
                return;
            }
            let now = if reads % fetch_every == 0 {
                ctx.git.tip(staging)
            } else {
                ctx.git.known_tip(staging)
            };
            let Ok(now) = now else {
                continue;
            };
            if now == seen {
                continue;
            }
            seen = now;
            let (settled, why) = match self.source.onto(ctx, &seen) {
                Ok(Rebase::Clean { onto, head, .. }) if head == onto => {
                    (Settled::Holds, "already holds this change")
                }
                Ok(Rebase::Conflict { files }) => (
                    Settled::Conflicts {
                        tip: seen.clone(),
                        files,
                    },
                    "conflicts with this change",
                ),
                Ok(Rebase::Clean { .. }) | Err(_)
                    if crate::manifests::candidate_policy_changed(ctx) =>
                {
                    (Settled::PolicyChanged, "changes the gate policy")
                }
                Ok(Rebase::Clean { .. }) | Err(_) => continue,
            };
            let step = format!("ending the gate: {staging} {} {why}", super::short(&seen));
            self.settle(settled, &step);
            return;
        }
    }

    /// Stops the gate's commands for `settled`, unless someone else stopped them first.
    fn settle(&self, settled: Settled, step: &str) {
        if self.activity.stop_itself() {
            *self
                .found
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(settled);
            self.activity.set_step(step);
        }
    }
}
