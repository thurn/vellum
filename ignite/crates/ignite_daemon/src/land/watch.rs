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
//! already replayed onto is not replayed or read again, and a replay that failed is tried again
//! at the next read.
//!
//! The first two results are confirmed twice, because `staging` and the worker go on while the
//! gate runs. The watcher ends the gate only for the tip that the remote names now, not for this
//! checkout's last fetch. Once the gate's commands have ended, [`Landing::confirmed`] replays the
//! change onto the newest tip again. When neither result holds there any more, for example after
//! a revert, the landing rebases onto that tip and gates in full instead of answering.
//!
//! [`while_unsettled`] watches the comparison of a failed replay check with `staging` in the same
//! way. It may build `staging` for many minutes, and nothing watched it before.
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
use ignite_core::protocol::client::Exit;
use ignite_core::traits::Rebase;

use super::base::{MovedTip, without_failed_families};
use super::frozen::policy_changed;
use super::replies::{conflict, is_conflict, nothing_to_land, stopped};
use super::staging_tip::Stage;
use super::{Landing, Stop, line, short, stop};
use crate::checks::GateRun;
use crate::server::{Context, error_reply};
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

/// What the replay onto one tip made, with the files of [`Replay::merged`].
type Probe = (Rebase, Option<Vec<String>>);

/// The ticket branch as it was gated. Both the gate and its rechecks must replay this
/// original head, since replaying a previous merge can hide a conflict or invent one.
/// The watcher, parallel family listings and the next pass share the last Git result.
pub(super) struct Replay {
    repo: PathBuf,
    head: Commit,
    last: Mutex<Option<(Commit, Probe)>>,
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
        Ok(self.resolved(ctx, tip)?.0)
    }

    /// The files whose conflicts with `tip` the replay onto it resolved by keeping both sides'
    /// added lines (`[land.merge_additions]`), which nobody has compiled; `None` when the
    /// replay needed none of that.
    pub(super) fn merged(
        &self,
        ctx: &Context,
        tip: &Commit,
    ) -> ignite_core::traits::Result<Option<Vec<String>>> {
        Ok(self.resolved(ctx, tip)?.1)
    }

    fn resolved(&self, ctx: &Context, tip: &Commit) -> ignite_core::traits::Result<Probe> {
        // Only probes for this landing serialize. A failed probe leaves the push path
        // free to try again.
        let mut last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((seen, probe)) = &*last
            && seen == tip
        {
            return Ok(probe.clone());
        }
        let mut result = ctx.git.replay(&self.repo, &self.head, tip)?;
        let mut merged = None;
        if let Rebase::Conflict { files } = &result
            && let Some(rule) = &ctx.config.land.merge_additions
            && files.iter().all(|file| rule.matches(file))
        {
            let resolves = |path: &str| rule.matches(path);
            let added = ctx
                .git
                .replay_additions(&self.repo, &self.head, tip, &resolves)?;
            if matches!(added, Rebase::Clean { .. }) {
                merged = Some(files.clone());
                result = added;
            }
        }
        *last = Some((tip.clone(), (result.clone(), merged.clone())));
        Ok((result, merged))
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
    // A restart into a new build waits for the gate to end before it stops the landing.
    let _gate = steps::current().map(|activity| activity.enter_gate());
    while_unsettled(ctx, source, tip, frozen, gate)
}

/// [`unless_settled`] for work of a landing that is not its gate: a restart does not wait for it.
pub(super) fn while_unsettled<T>(
    ctx: &Context,
    source: &Replay,
    tip: &Commit,
    frozen: Frozen<'_>,
    work: impl FnOnce() -> T,
) -> Result<T, (Settled, T)> {
    let Some(activity) = steps::current() else {
        return Ok(work());
    };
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
        let result = work();
        drop(done);
        result
    });
    let found = found
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    // Someone else's stop that arrived meanwhile stays, and the landing answers as stopped.
    match found {
        Some(settled) if activity.withdraw_own_stop() => Err((settled, result)),
        _ => Ok(result),
    }
}

impl Landing {
    /// Judges `settled`, which ended work on the commit of `source`, again on the newest tip of
    /// `staging`. `Err` is the landing's reply. `Ok` is that tip when the change neither
    /// conflicts with it nor is on it, so the landing must go on.
    ///
    /// A worker may have committed or rebased meanwhile. Files that only the older commit
    /// conflicts in would mislead the worker, so the reply is then about the branch as it is.
    ///
    /// `staging` may also move while the change is replayed here. So a conflict is the reply only
    /// once a read of `staging` after the replay still finds the tip that it names.
    pub(super) fn confirmed(
        &self,
        ctx: &Context,
        source: &Replay,
        settled: Settled,
    ) -> Result<Commit, Stop> {
        if matches!(settled, Settled::PolicyChanged | Settled::Frozen(_)) {
            return Err(settled.reply(ctx));
        }
        let mut refused: Option<(Commit, Stop)> = None;
        loop {
            let tip = match (Self::staging_tip(ctx, Stage::Confirming), refused) {
                (Ok(tip), Some((at, conflict))) if tip == at => return Err(conflict),
                // The conflict already found says more than a failed read.
                (Err(_), Some((_, conflict))) => return Err(conflict),
                (tip, _) => tip?,
            };
            if steps::stop_requested() {
                return Err(stopped());
            }
            let known = matches!(&settled, Settled::Conflicts { tip: at, .. } if *at == tip);
            match self.judge_at(ctx, source, &tip)? {
                None => return Ok(tip),
                Some(reply) if known || !is_conflict(&reply) => return Err(reply),
                Some(reply) => refused = Some((tip, reply)),
            }
        }
    }

    /// The reply that ends the landing of `source` at `tip`, or `None` when the change can land
    /// there.
    fn judge_at(&self, ctx: &Context, source: &Replay, tip: &Commit) -> Result<Option<Stop>, Stop> {
        let io = |error| Box::new(error_reply(&error));
        // `HEAD` is detached while a worker rebases, and while a landing's only tree has a
        // replay checked out. The branch has not moved in either case.
        let on_branch = self.trees.branch(&source.repo).map_err(io)?.is_some();
        let head = self.trees.head(&source.repo).map_err(io)?;
        if on_branch && head != source.head {
            let replay = ctx.git.replay(&source.repo, &head, tip).map_err(io)?;
            if let Rebase::Conflict { files } = replay {
                return Ok(Some(conflict(ctx, tip, &files)));
            }
            let moved = format!(
                "the branch moved from {} to {} during its landing",
                short(&source.head),
                short(&head)
            );
            let next = "run ignite land again, which gates the new commits";
            let lines = [line("conflict", moved), line("next", next)];
            return Ok(Some(stop(Exit::Conflict, &lines)));
        }
        Ok(match source.onto(ctx, tip).map_err(io)? {
            Rebase::Clean { onto, head, .. } if head == onto => Some(Settled::Holds.reply(ctx)),
            Rebase::Clean { .. } => None,
            Rebase::Conflict { files } => Some(conflict(ctx, tip, &files)),
        })
    }

    /// What a gate that [`unless_settled`] `ended` for `settled` comes to: the landing's reply,
    /// or, when [`Landing::confirmed`] finds that the reason is gone, a gate for the caller to
    /// run again on the newest tip with the families that this one finished.
    pub(super) fn ended_gate(
        &self,
        ctx: &Context,
        source: &Replay,
        settled: Settled,
        ended: Result<GateRun, MovedTip>,
    ) -> Result<Result<GateRun, MovedTip>, Stop> {
        let tip = self.confirmed(ctx, source, settled)?;
        let partial = match ended {
            // It passed before the stop reached it, and the push replays it onto the tip anyway.
            Ok(gated) if gated.run.passed() => return Ok(Ok(gated)),
            Ok(gated) => Box::new(without_failed_families(gated, &[])),
            Err(moved) => moved.partial,
        };
        Ok(Err(MovedTip {
            tip,
            partial,
            cause: "after an earlier tip had ended the gate, and this change can land on it",
        }))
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
            let Some((settled, why)) = self.look(&mut seen, reads % fetch_every == 0) else {
                continue;
            };
            let step = format!("ending the gate: {staging} {} {why}", short(&seen));
            self.settle(settled, &step);
            return;
        }
    }

    /// What the tip settles, and why, when it is no longer `seen`, which then names it. With
    /// `fetch` the tip comes from the remote, otherwise from this checkout's last fetch.
    fn look(&self, seen: &mut Commit, fetch: bool) -> Option<(Settled, &'static str)> {
        let ctx = self.ctx;
        let staging = &ctx.config.repository.staging;
        let now = if fetch {
            ctx.git.tip(staging)
        } else {
            ctx.git.known_tip(staging)
        };
        let now = now.ok().filter(|now| now != seen)?;
        let replay = self.source.onto(ctx, &now);
        let found = match &replay {
            Ok(Rebase::Clean { onto, head, .. }) if head == onto => {
                Some((Settled::Holds, "already holds this change"))
            }
            Ok(Rebase::Conflict { files }) => Some((
                Settled::Conflicts {
                    tip: now.clone(),
                    files: files.clone(),
                },
                "conflicts with this change",
            )),
            Ok(Rebase::Clean { .. }) | Err(_) => None,
        };
        // `staging` may have moved on since the last fetch.
        if found.is_some() && !fetch {
            return self.look(seen, true);
        }
        // A replay that failed is tried again at the next read.
        if replay.is_ok() {
            *seen = now;
        }
        found.or_else(|| {
            crate::manifests::candidate_policy_changed(ctx)
                .then_some((Settled::PolicyChanged, "changes the gate policy"))
        })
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
