//! A replay's checks in a landing tree: the wait for the tree, and the run in it.

use std::collections::HashSet;

use ignite_core::ids::{CheckName, Commit};
use ignite_core::traits::Error;

use super::super::base::NO_FREE_TREE;
use super::super::env::{CheckVerdict, GateTree, WaitGuard};
use super::super::kept_tree::{Kept, KeptTree};
use super::super::stale::{self, Heeds, ReadPaths, Stale};
use super::super::watch::Settled;
use super::cleared::Ended;
use super::held;
use super::planned::Recheck;
use super::recheck::not_run;
use super::turn::{self, Turns};
use super::{Landing, Rebased, Stop, stopped};
use crate::checks::{CheckRun, RunOptions};
use crate::server::Context;
use crate::steps;

/// What a run in a landing tree found.
pub(super) struct Ran {
    pub verdicts: Vec<CheckVerdict>,
    /// The run of [`Recheck::held`].
    pub held: CheckRun,
    /// How long the held checks ran, which go first.
    pub held_s: f64,
    /// How long the checks ran.
    pub seconds: f64,
    /// The files and directories that the checks read.
    pub reads: HashSet<String>,
    pub tree: KeptTree,
}

/// The verdicts of a run in a landing tree, the run of [`Recheck::held`] with how long it took, how
/// long all of it took and what the checks read.
type Results = (Vec<CheckVerdict>, (CheckRun, f64), f64, HashSet<String>);

/// How long a replay's recheck waits for a free landing tree before it gives up, and how often
/// it asks for one meanwhile.
///
/// The recheck ran in a landing tree leased at once, and when every landing tree was busy (two
/// on a machine, held by other landings' gates, tip rounds or prebuilds) it refused the landing
/// with "run ignite land again when a landing tree is free". In the three days to 2026-12-11 on
/// one machine, 81 of the 190 `ignite land` commands that landed nothing ended that way, and
/// one session ran `ignite land` 36 times in a row, each run rebasing and formatting again only
/// to find the trees still busy. A landing by verdict holds no landing tree of its own while it
/// rechecks (its gate runs in the ticket tree), so waiting here cannot deadlock two landings,
/// and the trees' holders free them within minutes. The landing waits as it waits for the
/// `staging` lease, and the bound only ends a wait on trees that something holds for good.
pub(in crate::land) const TREE_WAIT_S: f64 = 30.0 * 60.0;
const TREE_POLL_S: f64 = 15.0;

/// Every this many polls, the wait fetches the tip instead of reading this checkout's last fetch.
const FETCH_EVERY: u32 = 2;

impl Landing {
    /// Runs `recheck` at `commit`, the replayed commit or the `staging` commit under it, in a
    /// landing tree: the tree kept from the pass before, or one it waits for. A turn without a
    /// kept tree ends first, so that the lease is not held for a cold build. The held checks run
    /// first, and nothing else runs when one of them did not pass. A run on the replayed commit
    /// outside a turn gives up when `staging` has moved before it begins, or moves during it in a
    /// way that makes it useless (see [`stale`]). One that owes held checks or repairs goes on once
    /// it has begun ([`Recheck::finishes`]). Checks whose pass counts on any tip
    /// ([`Recheck::counts_on_any_tip`]) ignore tip moves even during checkout. When they outlast a turn,
    /// the lease is freed and they go on. `Ok(Err)` says why the pass ended first.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn verdicts_at(
        &self,
        ctx: &Context,
        holder: &str,
        candidate: &Rebased,
        commit: &Commit,
        recheck: &Recheck<'_>,
        skip: &HashSet<CheckName>,
        options: &RunOptions,
        turns: &mut Turns,
    ) -> Result<Result<Ran, Ended>, Stop> {
        match self.verdicts_at_or_settled(
            ctx, holder, candidate, commit, recheck, skip, options, turns, None,
        )? {
            Ok(Some(ran)) => Ok(Ok(ran)),
            Ok(None) => unreachable!("settled callback was not provided"),
            Err(why) => Ok(Err(why)),
        }
    }

    /// [`Landing::verdicts_at`], withdrawing the tree wait and returning `Ok(Ok(None))` when
    /// `settled` reports that existing comparison evidence answered the checks while waiting.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn verdicts_at_or_settled(
        &self,
        ctx: &Context,
        holder: &str,
        candidate: &Rebased,
        commit: &Commit,
        recheck: &Recheck<'_>,
        skip: &HashSet<CheckName>,
        options: &RunOptions,
        turns: &mut Turns,
        mut settled: Option<&mut dyn FnMut() -> bool>,
    ) -> Result<Result<Option<Ran>, Ended>, Stop> {
        let holder = format!("{holder}:replay");
        // A cloud container's one tree is warm from the gate, whether or not a pass kept it.
        if !self.trees.lends_only_tree() {
            turns.needs_kept_tree();
        }
        let mut kept = turns.kept.take();
        let limit_s = if turns.has_turn() {
            turn::TREE_WAIT_S
        } else {
            TREE_WAIT_S
        };
        let counts = *commit == candidate.head
            && recheck.counts_on_any_tip(&ctx.config.land.recheck_on_overlap);
        let (heeds, skips, at_limit) =
            turns.rules(*commit == candidate.head, counts, recheck.finishes());
        let in_turn = turns.has_turn();
        // A fixed turn excludes other pushes. Checks that count on any tip can
        // outlast their lease, so keep watching them for conflicts.
        let watch = (!in_turn || counts).then_some((heeds, skips));
        let mut families = recheck.tree_families.to_vec();
        families.extend(recheck.held.iter().map(|check| check.family().to_owned()));
        let mut partial_verdicts = Vec::new();
        let mut partial_held = (CheckRun::default(), 0.0);
        let mut cut_off = None;
        let mut moved = None;
        let mut answered = false;
        let ran = turns.limited(ctx, at_limit, || {
            let replay = self
                .wait_for_tree_until(ctx, &holder, commit, &families, limit_s, |polls| {
                    if heeds != Heeds::Nothing {
                        moved = Self::moved_while_waiting(ctx, &candidate.onto, polls);
                    }
                    if moved.is_some() {
                        return true;
                    }
                    if polls > 0 && settled.as_deref_mut().is_some_and(|check| check()) {
                        answered = true;
                        return true;
                    }
                    false
                })
                .map(|leased| {
                    let tree = leased?;
                    if let Some(kept) = kept.take() {
                        kept.leased_again(&tree);
                    }
                    let found =
                        self.run_in(ctx, &tree, &candidate.onto, recheck, skip, options, watch);
                    let tree = KeptTree::new(self.trees.clone(), tree, commit.clone());
                    Some((found, tree))
                });
            if steps::stop_requested() {
                if let Ok(Some((found, tree))) = replay {
                    (partial_verdicts, partial_held) = match found {
                        Ok((verdicts, held, ..)) => (verdicts, held),
                        Err(stale) => (stale.verdicts, (*stale.held.0, stale.held.1)),
                    };
                    cut_off = Some(tree);
                }
                return Err(stopped());
            }
            replay.map_err(|error| not_run(candidate, recheck, &error.to_string()))
        })?;
        // A run at `staging` says nothing of the change, so none of its passes is the replay's.
        let on_replay = *commit == candidate.head;
        if counts && in_turn && !turns.has_turn() {
            turns.still_due();
        }
        if answered {
            if let Some(kept) = kept {
                turns.kept.set(kept);
            }
            return Ok(Ok(None));
        }
        if let (Some(None), Some(tip)) = (&ran, moved) {
            if let Some(kept) = kept {
                turns.kept.set(kept);
            }
            let stale = Stale::before_checks(tip);
            let staging = &ctx.config.repository.staging;
            let why = turns.went_stale(staging, &candidate.onto, &stale);
            return Ok(Err(Ended::new(why, &[])));
        }
        let Some(ran) = ran else {
            // The next pass continues the build that the limit stopped. A tree freed here may go
            // to another landing, and a cloud container's checkout would return to the ticket's
            // branch, which gives every file that landed since its base a new modification time.
            if let Some(tree) = cut_off.or(kept) {
                turns.kept.set(tree);
            }
            if !on_replay {
                partial_verdicts.clear();
                partial_held = (CheckRun::default(), 0.0);
            }
            turns.remember_verdicts(&candidate.onto, &partial_verdicts, 0.0);
            turns.remember_held(&candidate.onto, &partial_held.0, partial_held.1);
            let why = turns.ahead_stopped();
            let why = why.unwrap_or_else(|| turns.over_limit("recheck"));
            return Ok(Err(Ended::new(why, &partial_verdicts)));
        };
        self.finish_verdicts(ctx, candidate, recheck, on_replay, limit_s, turns, ran)
    }

    #[allow(clippy::type_complexity, clippy::too_many_arguments)]
    fn finish_verdicts(
        &self,
        ctx: &Context,
        candidate: &Rebased,
        recheck: &Recheck<'_>,
        on_replay: bool,
        limit_s: f64,
        turns: &mut Turns,
        ran: Option<(Result<Results, Stale>, KeptTree)>,
    ) -> Result<Result<Option<Ran>, Ended>, Stop> {
        match ran {
            None if turns.has_turn() => {
                turns.end();
                let why = format!(
                    "this landing's turn ended because {NO_FREE_TREE} within {limit_s:.0} seconds"
                );
                Ok(Err(Ended::new(why, &[])))
            }
            None => Err(not_run(
                candidate,
                recheck,
                &self.tree_wait_timeout(limit_s),
            )),
            Some((Ok((verdicts, (held, held_s), seconds, reads)), tree)) => Ok(Ok(Some(Ran {
                verdicts,
                held,
                held_s,
                seconds,
                reads,
                tree,
            }))),
            Some((Err(mut stale), tree)) => {
                if !on_replay {
                    stale.verdicts.clear();
                    stale.held = Default::default();
                }
                turns.remember_verdicts(&candidate.onto, &stale.verdicts, 0.0);
                turns.remember_held(&candidate.onto, &stale.held.0, stale.held.1);
                if let Some(files) = stale.conflicts.clone() {
                    let tip = stale.tip;
                    let settled = Settled::Conflicts { tip, files };
                    stale.tip = self.confirmed(ctx, recheck.source, settled)?;
                }
                turns.kept.set(tree);
                let staging = &ctx.config.repository.staging;
                let why = turns.went_stale(staging, &candidate.onto, &stale);
                Ok(Err(Ended::new(why, &stale.verdicts)))
            }
        }
    }

    /// Runs the checks that failed on a replay at `commit`, the staging commit it was replayed
    /// onto, in a tree from [`Landing::wait_for_tree_until`]. Returns `Ok(None)` when comparison
    /// evidence arrives while waiting, otherwise the seconds they ran and the tree. When that is
    /// the tree in `kept`, it goes from the replay to `commit` without being freed between them.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn run_at_base(
        &self,
        ctx: &Context,
        holder: &str,
        commit: &Commit,
        checks: &[CheckName],
        options: &RunOptions,
        kept: &mut Kept,
        settled: &mut dyn FnMut() -> bool,
    ) -> Result<Option<Ran>, Error> {
        let mut answered = false;
        let tree = self.wait_for_tree_until(ctx, holder, commit, &[], TREE_WAIT_S, |polls| {
            if polls > 0 && settled() {
                answered = true;
                return true;
            }
            false
        })?;
        if answered {
            return Ok(None);
        }
        let tree = tree.ok_or_else(|| Error::Conflict(self.tree_wait_timeout(TREE_WAIT_S)))?;
        if let Some(kept) = kept.take() {
            kept.leased_again(&tree);
        }
        let started = ctx.clock.now();
        let verdicts = self
            .gate
            .run_checks_and_families(ctx, &tree, checks, &[], None, options);
        let seconds = ctx.clock.now().seconds_since(started);
        Ok(Some(Ran {
            verdicts,
            held: CheckRun::default(),
            held_s: 0.0,
            seconds,
            reads: HashSet::new(),
            tree: KeptTree::new(self.trees.clone(), tree, commit.clone()),
        }))
    }

    /// Runs `recheck` in the leased `tree`, for a replay onto `onto`. `Err` when `staging` moved
    /// and `heeds` lets the recheck end for that. With `skips` it also ends, whatever its time,
    /// when its checks are listed, none has begun and the newest tip changes what they read.
    #[allow(clippy::too_many_arguments)]
    fn run_in(
        &self,
        ctx: &Context,
        tree: &GateTree,
        onto: &Commit,
        recheck: &Recheck<'_>,
        skip: &HashSet<CheckName>,
        options: &RunOptions,
        watch: Option<(Heeds, bool)>,
    ) -> Result<Results, Stale> {
        if watch.is_some_and(|(heeds, _)| heeds != Heeds::Nothing)
            && let Ok(tip) = ctx.git.tip(&ctx.config.repository.staging)
            && tip != *onto
        {
            return Err(Stale::before_checks(tip));
        }
        let started = ctx.clock.now();
        let run = |reads: &ReadPaths| {
            let held = self.run_held(ctx, tree, recheck.held, options, reads);
            let refused = !held::unproven(recheck.held, &held).is_empty();
            let held_s = ctx.clock.now().seconds_since(started).max(0.0);
            let verdicts = if refused || recheck.judges_nothing() {
                Vec::new()
            } else {
                self.gate.run_replay(
                    ctx,
                    tree,
                    recheck.checks,
                    recheck.families,
                    recheck.sides,
                    skip,
                    options,
                    reads,
                )
            };
            (verdicts, (held, held_s), reads.take())
        };
        let ran = if let Some((heeds, skips)) = watch {
            stale::unless_stale(ctx, onto, recheck.source, heeds, skips, run)
        } else {
            Ok(run(&ReadPaths::default()))
        };
        let seconds = ctx.clock.now().seconds_since(started);
        ran.map(|(verdicts, held, reads)| (verdicts, held, seconds, reads))
            .map_err(|(mut stale, (verdicts, held, _))| {
                stale.ran_s = Some(seconds);
                stale.verdicts = verdicts;
                stale.held = (Box::new(held.0), held.1);
                stale
            })
    }

    /// The tip, if it has moved from `onto` by the poll numbered `polls` of the wait for a tree.
    ///
    /// A moved tip can leave the next pass with fewer checks, or with nothing left to land.
    /// Return to the replay planner before acquiring a tree for the old pass.
    fn moved_while_waiting(ctx: &Context, onto: &Commit, polls: u32) -> Option<Commit> {
        // The pass read the tip just before its first try.
        if polls == 0 {
            return None;
        }
        let staging = &ctx.config.repository.staging;
        let tip = if polls.is_multiple_of(FETCH_EVERY) {
            ctx.git.tip(staging)
        } else {
            ctx.git.known_tip(staging)
        };
        tip.ok().filter(|tip| tip != onto)
    }

    /// Withdraws the request when the pass is obsolete before trying to lease again.
    pub(in crate::land) fn wait_for_tree_until(
        &self,
        ctx: &Context,
        holder: &str,
        commit: &Commit,
        families: &[String],
        limit_s: f64,
        mut obsolete: impl FnMut(u32) -> bool,
    ) -> Result<Option<GateTree>, Error> {
        let products = self.gate.family_products(families);
        let started = ctx.clock.now();
        let mut polls = 0;
        let mut guard = WaitGuard {
            trees: self.trees.as_ref(),
            holder,
            active: false,
        };
        loop {
            if steps::stop_requested() {
                return Err(Error::Conflict("the landing was stopped".to_owned()));
            }
            if obsolete(polls) {
                return Ok(None);
            }
            if let Some(tree) = self
                .trees
                .lease_landing_for_replay(holder, commit, &products)?
            {
                guard.active = false;
                return Ok(Some(tree));
            }
            guard.active = true;
            if steps::stop_requested() {
                return Err(Error::Conflict("the landing was stopped".to_owned()));
            }
            let elapsed = ctx.clock.now().seconds_since(started);
            if elapsed >= limit_s {
                return Ok(None);
            }
            // A try that succeeds also resets the tree, which is work and not a wait.
            let waiting = steps::waiting("a free landing tree");
            (self.pause)(TREE_POLL_S);
            drop(waiting);
            polls += 1;
        }
    }

    pub(in crate::land) fn tree_wait_timeout(&self, elapsed: f64) -> String {
        let waited_s = elapsed.max(0.0).round() as u64;
        let minutes = waited_s / 60;
        let rem_s = waited_s % 60;
        let duration = if rem_s == 0 {
            format!("{minutes} minutes ({waited_s}s)")
        } else {
            format!("{minutes} minutes {rem_s} seconds ({waited_s}s)")
        };
        let holders = self.trees.landing_holders().unwrap_or_default();
        if holders.is_empty() {
            format!("{NO_FREE_TREE} after waiting {duration}")
        } else {
            format!(
                "{NO_FREE_TREE} after waiting {duration}; held by {}",
                holders.join(", ")
            )
        }
    }
}
