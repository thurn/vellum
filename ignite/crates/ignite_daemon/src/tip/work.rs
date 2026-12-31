//! The real [`TipWork`]: the check runner in a leased landing tree, and the landings from git.

use ignite_core::protocol::hub::RunStage;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use ignite_core::ids::{CheckName, Commit, TreeId};
use ignite_core::inputs::ChangedPaths;
use ignite_core::protocol::hub::{IncompleteReason, LandedCommit};
use ignite_core::protocol::{Class, Outcome};
use ignite_core::traits::{Clock, Error, Reserve, Result};

use ignite_git::changed::CommitPaths;

use super::{
    BatchTarget, CachedTipSet, FamilyFilter, ListingPhase, TipCheck, TipLanding, TipRun, TipSet,
    TipWork,
};
use crate::checks::plan::edited;
use crate::checks::{BUILD_FAILED, CheckRun, Checks, RunOptions, Scoring};
use crate::land::env::{GateTree, LandTrees, WaitGuard};
use crate::server::Context;

/// How long a tip round waits for a landing tree before it leaves a family's checks for a later
/// round. A landing, another family or an attribution probe can free a tree in the meantime.
const TREE_WAIT_S: f64 = 900.0;

/// How long a tip round waits for a landing tree while it keeps one free before it may take that
/// one too. On 2026-12-09 a release candidate run (a verb since removed) held one of cygnus's two
/// landing trees for an hour. A tip round leaves one tree free for a replay recheck, so it could lease neither, and
/// each round ended after [`TREE_WAIT_S`] with nothing run. A replay recheck or a landing that
/// finds no tree waits for one of the round's families to finish, but a round that runs nothing
/// keeps `master` where it is.
const RESERVE_WAIT_S: f64 = 300.0;

/// When work of a tip round may take the last free landing tree.
#[derive(Clone, Copy)]
enum LastTree {
    /// After [`RESERVE_WAIT_S`], of which the work counts as having waited this many seconds. From
    /// then on it waits as a landing's replay does (see [`CheckTipWork::lease_after`]).
    Waited(f64),
    /// After [`RESERVE_WAIT_S`], while no replay waits, and without registering a wait. This is
    /// for work that nothing waits for and that frees its tree as soon as a replay waits: a sweep
    /// of deferred checks, or a whole listing after a train.
    ///
    /// Such work used to leave the last tree alone however long it waited. On December 30, 2026,
    /// one landing used one of multivac's two landing trees for most of 75 minutes, and idle
    /// audits, which may take the last tree, held the other in turn. Between 2:31 and 4:12 PM
    /// Pacific six sweeps each waited 15 minutes for a tree and ran nothing, while five families
    /// went over 24 hours without a verdict at `master`.
    WhileNoReplayWaits,
    /// Never, however long it waits.
    Never,
}

/// How often a tip round that waits for a landing tree asks for one again.
const TREE_POLL: Duration = if cfg!(test) {
    Duration::from_millis(1)
} else {
    Duration::from_secs(5)
};

/// Lists and runs checks with [`Checks`] in a landing tree leased at the commit. In the daemon
/// the trees are the machine's own; in a tip round's verb process they are leased from the
/// daemon (see `crate::verbproc`), owned by the round's handle, so a restarted daemon keeps them.
pub struct CheckTipWork {
    pub checks: Arc<Checks>,
    pub trees: Arc<dyn LandTrees>,
    /// How many landing trees the machine has.
    pub landing_trees: usize,
    /// How long the round has napped waiting for a tree to lease (see [`TreeWait`]).
    pub tree_wait: TreeWait,
    /// The tree the round under way keeps leased at its commit (see [`kept`]).
    pub round_tree: RoundTree,
}

/// Seconds a tip round has spent waiting for a landing tree that a landing, an agent or another
/// family held. It is waiting for a resource, as waiting for cores is, and no work of Ignite's
/// own: the round's record counts it apart, so a round that queued for a tree shows that time
/// neither as "Ignite's own work between commands" nor as a wait for cores.
#[derive(Default)]
pub struct TreeWait(std::sync::Mutex<f64>);

impl TreeWait {
    fn add(&self, seconds: f64) {
        *self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) += seconds.max(0.0);
    }

    fn take(&self) -> f64 {
        std::mem::take(
            &mut *self
                .0
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        )
    }
}

/// A landing tree held until every worker in the phase has finished using it. It then goes
/// back to the round when the round keeps it (see [`kept`]), and is freed otherwise.
pub struct BatchTree {
    id: TreeId,
    trees: Arc<dyn LandTrees>,
    commit: Commit,
    round: RoundTree,
}

impl BatchTree {
    pub(crate) fn id(&self) -> &TreeId {
        &self.id
    }
}

impl Drop for BatchTree {
    fn drop(&mut self) {
        if let Err(error) = self
            .round
            .give_back(self.trees.as_ref(), &self.id, &self.commit)
        {
            eprintln!(
                "ignite: cannot release {} after tip checks: {error}",
                self.id
            );
        }
    }
}

impl CheckTipWork {
    /// The trees a tip round's or landing's lease leaves free: one, so that a replay recheck
    /// can still run while attribution probes and the round's families hold the rest. On a
    /// one-tree machine, tip checks need the only tree to make progress.
    const fn keep_free(&self) -> usize {
        if self.landing_trees > 1 { 1 } else { 0 }
    }

    /// Calls `f` with a landing tree at `commit` leased for `holder`, and frees the tree again
    /// unless the round keeps it. At the round's commit that is the tree the round keeps, when
    /// no other step uses it (see [`kept`]). Otherwise leases that may be held at once need
    /// holders of their own: a lease owned by a handle is given back to the same handle and
    /// holder (see `crate::trees`). Among free trees it prefers the one that built the most of
    /// `products` nearest `commit`, so that a family's build reuses what an earlier round built.
    /// It waits while no tree can be leased without using the one reserved for landings (see
    /// [`wait_for_tree`]).
    fn at_for<T>(
        &self,
        ctx: &Context,
        holder: &str,
        commit: &Commit,
        products: &[String],
        f: impl FnOnce(&TreeId) -> T,
    ) -> Result<T> {
        self.at_after(ctx, holder, commit, products, LastTree::Waited(0.0), f)
    }

    /// [`Self::at_for`] for work that may take the last free tree as `last` says.
    fn at_after<T>(
        &self,
        ctx: &Context,
        holder: &str,
        commit: &Commit,
        products: &[String],
        last: LastTree,
        f: impl FnOnce(&TreeId) -> T,
    ) -> Result<T> {
        let tree = match self.round_tree.take(commit) {
            Some(tree) => tree,
            None => {
                self.wait_for_lease_after(ctx, holder, commit, products, last)?
                    .tree
            }
        };
        let value = f(&tree);
        self.round_tree
            .give_back(self.trees.as_ref(), &tree, commit)?;
        Ok(value)
    }

    /// Runs `checks` in a tree leased for `holder`, which may be the last free one as `last` says.
    fn run_after(
        &self,
        ctx: &Context,
        holder: &str,
        commit: &Commit,
        checks: &[CheckName],
        options: &RunOptions,
        last: LastTree,
    ) -> Vec<TipRun> {
        let products =
            self.products_for(|family| checks.iter().any(|check| check.family() == family));
        match self.at_after(ctx, holder, commit, &products, last, |tree| {
            self.checks.run(ctx, tree, checks, options)
        }) {
            Ok(run) => tip_runs(&run, &self.family_needs(), &self.build_families()),
            Err(error) => not_run(checks.iter(), &error),
        }
    }

    /// Leases a landing tree for `holder`, which may be the last free one as `last` says. A wait
    /// that [`Self::lease_after`] registered is withdrawn when this ends without a tree.
    fn wait_for_lease_after(
        &self,
        ctx: &Context,
        holder: &str,
        commit: &Commit,
        products: &[String],
        last: LastTree,
    ) -> Result<GateTree> {
        self.round_tree.yield_for(self.trees.as_ref(), commit);
        let mut guard = WaitGuard {
            trees: self.trees.as_ref(),
            holder,
            active: false,
        };
        wait_for_tree(
            ctx.clock.as_ref(),
            |waited| {
                let already = match last {
                    LastTree::Waited(already) => already,
                    LastTree::WhileNoReplayWaits | LastTree::Never => {
                        // Keeping none free stops an idle audit for its tree, but still leaves
                        // one for each replay that waits.
                        let takes_last = matches!(last, LastTree::WhileNoReplayWaits)
                            && waited >= RESERVE_WAIT_S;
                        let keep_free = if takes_last { 0 } else { self.keep_free() };
                        return self.try_lease_keeping(holder, commit, products, keep_free);
                    }
                };
                let waited = already + waited;
                guard.active = waited >= RESERVE_WAIT_S;
                let leased = self.lease_after(holder, commit, products, waited)?;
                guard.active &= leased.is_none();
                Ok(leased)
            },
            || {
                let napped = ctx.clock.now();
                match crate::steps::current() {
                    Some(activity) => {
                        let _ = activity.wait_stop_requested(TREE_POLL);
                    }
                    None => std::thread::sleep(TREE_POLL),
                }
                self.tree_wait.add(ctx.clock.now().seconds_since(napped));
            },
        )
    }

    /// Leases a landing tree after `waited` seconds of waiting for one. A round that may take the
    /// last free tree registers as waiting for one, as a landing's replay does, so that a landing
    /// that waits for the integration branch's lease gives its tree up. The join of a shipped
    /// train may hold that lease itself: on December 23 one waited 15 minutes for a tree while
    /// three landings that waited for its lease kept all three. A round that leaves a tree free
    /// registers nothing, so it takes no landing's tree.
    fn lease_after(
        &self,
        holder: &str,
        commit: &Commit,
        products: &[String],
        waited: f64,
    ) -> Result<Option<GateTree>> {
        if waited >= RESERVE_WAIT_S {
            self.trees
                .lease_landing_for_replay(holder, commit, products)
        } else {
            self.try_lease_keeping(holder, commit, products, self.keep_free())
        }
    }

    /// Leases a landing tree while more than [`CheckTipWork::keep_free`] trees are free, so
    /// that attribution probes or a replay recheck can still lease one.
    fn try_lease(
        &self,
        holder: &str,
        commit: &Commit,
        products: &[String],
    ) -> Result<Option<GateTree>> {
        self.try_lease_keeping(holder, commit, products, self.keep_free())
    }

    /// Leases a landing tree while more than `keep_free` trees are free.
    fn try_lease_keeping(
        &self,
        holder: &str,
        commit: &Commit,
        products: &[String],
        keep_free: usize,
    ) -> Result<Option<GateTree>> {
        if products.is_empty() {
            self.trees.lease_landing_keeping(holder, commit, keep_free)
        } else {
            self.trees
                .lease_landing_for_products_keeping(holder, commit, products, keep_free)
        }
    }

    /// The products each family needs, by family name, to tell which build a check waits on.
    fn family_needs(&self) -> HashMap<String, Vec<String>> {
        self.checks
            .families()
            .map(|(name, family)| (name.to_owned(), family.needs.clone()))
            .collect()
    }

    /// The families declared `builds = true`, whose checks fail when the code does not compile.
    fn build_families(&self) -> HashSet<String> {
        self.checks
            .families()
            .filter(|(_, family)| family.builds)
            .map(|(name, _)| name.to_owned())
            .collect()
    }

    /// The products that families for which `wanted` holds build to list or run their checks.
    fn products_for(&self, wanted: impl Fn(&str) -> bool) -> Vec<String> {
        let products: std::collections::BTreeSet<_> = self
            .checks
            .families()
            .filter(|(name, _)| wanted(name))
            .flat_map(|(_, family)| {
                family
                    .needs
                    .iter()
                    .chain(family.list_needs.iter().flatten())
            })
            .cloned()
            .collect();
        products.into_iter().collect()
    }

    /// [`CheckTipWork::at_for`] for one lease at a time, as listing and single runs take, in
    /// the free tree that holds the most of `products` at `commit`.
    ///
    /// Asking for no product gave the tree whose checkout was nearest the commit. A landing
    /// that had just reset a tree to a newer commit made that tree look as near as the one the
    /// round had built in, so a tip round's second pass at the same commit listed and reran
    /// its cached failures in the other tree and built `client` there from scratch: on
    /// 2026-12-09 cygnus built it in landing-2 and then in landing-1 for one commit, 585 and
    /// 1,155 CPU-seconds.
    fn at<T>(
        &self,
        ctx: &Context,
        commit: &Commit,
        products: &[String],
        f: impl FnOnce(&TreeId) -> T,
    ) -> Result<T> {
        self.at_for(ctx, &format!("tip {commit}"), commit, products, f)
    }
}

impl TipWork for CheckTipWork {
    fn candidate_history(
        &self,
        ctx: &Context,
        master: &Commit,
        staging: &Commit,
    ) -> Result<Vec<Commit>> {
        if ctx.config.effective_train().is_some() {
            return ignite_git::refs::integration_history(&ctx.repo, master, staging);
        }
        ignite_git::refs::commits_between(&ctx.repo, master, staging)
    }
    fn checks(&self, ctx: &Context, commit: &Commit, phase: ListingPhase) -> Result<TipSet> {
        let products = self.products_for(|_| true);
        self.at(ctx, commit, &products, |tree| {
            self.checks
                .regression_checks_for(ctx, tree, phase, Class::Tip)
        })?
    }

    fn candidate_checks(
        &self,
        ctx: &Context,
        commit: &Commit,
        phase: ListingPhase,
        witnesses: &std::collections::BTreeSet<CheckName>,
        off_platforms: &std::collections::BTreeSet<ignite_core::config::Os>,
        filter: FamilyFilter<'_>,
        urgent: bool,
    ) -> Result<TipSet> {
        if urgent
            && ctx.config.effective_train().is_none()
            && witnesses.is_empty()
            && off_platforms.is_empty()
            && matches!(filter, FamilyFilter::All)
        {
            return self.checks(ctx, commit, phase);
        }
        let builds = self.build_families();
        // A train round lists its build families first and keeps the tree for the rest, so it
        // looks for the tree that holds the most of everything it will build.
        let train = ctx.config.effective_train().is_some();
        let products = self.products_for(|family| {
            let is_build = builds.contains(family);
            train || phase.includes(is_build) && filter.includes(family, is_build)
        });
        // Nothing of a train round runs before its listing, so an urgent train listing may take
        // the last free tree at once, as `run` does. Nothing waits for a deferred sweep or a whole
        // listing after a train.
        let last = if !urgent {
            LastTree::WhileNoReplayWaits
        } else if train {
            LastTree::Waited(RESERVE_WAIT_S)
        } else {
            LastTree::Waited(0.0)
        };
        let holder = format!("tip {commit}");
        self.at_after(ctx, &holder, commit, &products, last, |tree| {
            let target = BatchTarget {
                commit,
                tree: Some(tree),
            };
            self.candidate_checks_at(ctx, target, phase, witnesses, off_platforms, filter)
        })?
    }

    fn candidate_checks_at(
        &self,
        ctx: &Context,
        target: BatchTarget<'_>,
        phase: ListingPhase,
        witnesses: &std::collections::BTreeSet<CheckName>,
        off_platforms: &std::collections::BTreeSet<ignite_core::config::Os>,
        filter: FamilyFilter<'_>,
    ) -> Result<TipSet> {
        let Some(tree) = target.tree else {
            return self.candidate_checks(
                ctx,
                target.commit,
                phase,
                witnesses,
                off_platforms,
                filter,
                true,
            );
        };
        self.checks
            .regression_with_witnesses_in(ctx, tree, phase, witnesses, off_platforms, filter)
    }

    fn read_records(&self, ctx: &Context, from: &Commit, target: BatchTarget<'_>) {
        let Some(tree) = target.tree else {
            return;
        };
        let read = changed_paths(ctx, from, target.commit)
            .and_then(|changed| self.checks.read_records(ctx, tree, &changed));
        if let Err(error) = read {
            eprintln!(
                "ignite: tip {}: check records not read while listing: {error}",
                target.commit
            );
        }
    }

    fn check_states(
        &self,
        _ctx: &Context,
        family: &str,
    ) -> Result<HashMap<CheckName, ignite_core::protocol::hub::CheckState>> {
        self.checks.check_states(family)
    }

    fn cached_checks(&self, ctx: &Context, commit: &Commit) -> Result<Option<CachedTipSet>> {
        let tree = if let Some(tree) = self.round_tree.take(commit) {
            tree
        } else {
            self.round_tree.yield_for(self.trees.as_ref(), commit);
            let holder = format!("tip ancestor {commit}");
            let Some(lease) = self.try_lease(&holder, commit, &[])? else {
                return Ok(None);
            };
            lease.tree
        };
        let listing = self.checks.cached_regression_checks(ctx, &tree);
        self.round_tree
            .give_back(self.trees.as_ref(), &tree, commit)?;
        listing.map(Some)
    }

    fn staging_gate(
        &self,
        ctx: &Context,
        commit: &Commit,
        leased: &dyn Fn(),
    ) -> Result<Option<Vec<CheckName>>> {
        let mut options = options(false, true);
        options.stage = RunStage::Gate;
        // Landings wait for this gate, so it may take the last free tree at once. On December 23
        // the join of a shipped train waited 5 minutes beside a free tree, and lost its race.
        let holder = format!("tip {commit}");
        let tree = self
            .wait_for_lease_after(ctx, &holder, commit, &[], LastTree::Waited(RESERVE_WAIT_S))?
            .tree;
        leased();
        let gated = self.checks.gate(ctx, &tree, &options);
        self.round_tree
            .give_back(self.trees.as_ref(), &tree, commit)?;
        Ok(gated.run.passed().then_some(gated.displaced_catches))
    }

    fn copy_gate(
        &self,
        ctx: &Context,
        commit: &Commit,
        changed: &[String],
        earlier: &mut CopyGates,
    ) -> Result<Option<Vec<CheckName>>> {
        self.gate_copy(ctx, commit, changed, earlier)
    }

    fn begin_round(&self, commit: &Commit) {
        self.round_tree.begin(self.trees.as_ref(), commit);
    }

    fn end_round(&self) {
        self.round_tree.end(self.trees.as_ref());
    }

    fn run(
        &self,
        ctx: &Context,
        commit: &Commit,
        checks: &[CheckName],
        rerun: bool,
        pre_move: bool,
    ) -> Vec<TipRun> {
        // The tip loop waits for these runs, so they may take the last free tree, or one that
        // idle work holds, at once. The four probes of release train 34's culprit search
        // (December 23) took 8 to 12 minutes each, and 5 of them passed before it was allowed to.
        let last = LastTree::Waited(if pre_move { RESERVE_WAIT_S } else { 0.0 });
        let holder = format!("tip {commit}");
        let options = options(rerun, pre_move);
        self.run_after(ctx, &holder, commit, checks, &options, last)
    }

    fn run_beside(
        &self,
        ctx: &Context,
        commit: &Commit,
        checks: &[CheckName],
        rerun: bool,
    ) -> Vec<TipRun> {
        // The two searches can probe one commit at once, and a lease is given back to the same
        // holder, so this one needs a holder of its own.
        let holder = format!("tip beside {commit}");
        let options = options(rerun, true);
        self.run_after(ctx, &holder, commit, checks, &options, LastTree::Never)
    }

    fn run_at(
        &self,
        ctx: &Context,
        target: BatchTarget<'_>,
        checks: &[CheckName],
        rerun: bool,
        pre_move: bool,
    ) -> Vec<TipRun> {
        let Some(tree) = target.tree else {
            return self.run(ctx, target.commit, checks, rerun, pre_move);
        };
        let options = options(rerun, pre_move);
        let run = self.checks.run(ctx, tree, checks, &options);
        tip_runs(&run, &self.family_needs(), &self.build_families())
    }

    fn lease_batch_tree(
        &self,
        ctx: &Context,
        commit: &Commit,
        families: &[String],
        urgent: bool,
    ) -> Result<Option<BatchTree>> {
        let id = if let Some(tree) = self.round_tree.take(commit) {
            tree
        } else {
            let products = self.products_for(|name| families.iter().any(|family| family == name));
            let holder = format!("tip batches {commit}");
            let last = if urgent {
                LastTree::Waited(0.0)
            } else {
                LastTree::WhileNoReplayWaits
            };
            self.wait_for_lease_after(ctx, &holder, commit, &products, last)?
                .tree
        };
        Ok(Some(BatchTree {
            id,
            trees: self.trees.clone(),
            commit: commit.clone(),
            round: self.round_tree.clone(),
        }))
    }

    fn run_batches(
        &self,
        ctx: &Context,
        target: BatchTarget<'_>,
        family: &str,
        batches: &[(u32, Vec<CheckName>)],
        callbacks: &crate::checks::BatchCallbacks<'_>,
        pre_move: bool,
    ) -> (Vec<TipRun>, usize) {
        let options = options(false, pre_move);
        let needs = self.family_needs();
        let run = |tree: &TreeId| {
            self.checks
                .run_batches(ctx, tree, family, batches, &options, callbacks)
        };
        let ran = if let Some(tree) = target.tree {
            Ok(run(tree))
        } else {
            let products = needs.get(family).map_or_default(Vec::as_slice);
            self.at_for(
                ctx,
                &format!("tip {} {family}", target.commit),
                target.commit,
                products,
                run,
            )
        };
        match ran {
            Ok((run, ran)) => (tip_runs(&run, &needs, &self.build_families()), ran),
            Err(error) => (
                not_run(batches.iter().flat_map(|(_, names)| names), &error),
                0,
            ),
        }
    }

    fn replay_waits(&self) -> bool {
        self.trees.replay_waits()
    }

    fn covered_by(&self) -> std::collections::BTreeMap<String, String> {
        self.checks.covered_by().clone()
    }

    fn single_batch(&self) -> std::collections::BTreeSet<String> {
        self.checks.single_batch()
    }

    fn tip_claim_seconds(&self) -> std::collections::BTreeMap<String, f64> {
        self.checks.tip_claim_seconds()
    }

    fn take_tree_wait_s(&self) -> f64 {
        self.tree_wait.take()
    }

    fn family_budgets(
        &self,
    ) -> std::collections::BTreeMap<String, ignite_core::family_budget::FamilyBudget> {
        self.checks
            .families()
            .filter_map(|(name, family)| Some((name.to_owned(), family.budget?)))
            .collect()
    }

    fn exploration_families(&self) -> std::collections::BTreeSet<String> {
        self.checks.exploration_families()
    }

    fn family_resources(&self) -> std::collections::BTreeMap<String, Vec<String>> {
        self.checks
            .families()
            .filter(|(_, family)| !family.resources.is_empty())
            .map(|(name, family)| (name.to_owned(), family.resources.clone()))
            .collect()
    }

    /// One family for each tree it may lease past [`CheckTipWork::keep_free`], and at least one.
    /// Families compete for the same cores, and a run that planned for more families than it may
    /// lease trees would leave the extra families waiting.
    fn parallel(&self) -> usize {
        self.landing_trees.saturating_sub(self.keep_free()).max(1)
    }

    /// Names the families from the newest listing this machine keeps of each, so nothing is
    /// built, keyed or listed for it. The round lists a named family at the head.
    fn edited_families(&self, ctx: &Context, from: &Commit, to: &Commit) -> BTreeSet<String> {
        let Ok(changed) = changed_paths(ctx, from, to)
            .inspect_err(|error| eprintln!("ignite: tip {to}: no changed paths: {error}"))
        else {
            return BTreeSet::new();
        };
        let index = ChangedPaths::new(&changed);
        let holds_edited = |family: &str| {
            let kept = self.checks.latest_listing(family);
            kept.is_some_and(|kept| kept.checks.iter().any(|c| edited(&c.check, &index)))
        };
        let families = self.checks.families().map(|(name, _)| name);
        families
            .filter(|name| holds_edited(name))
            .map(str::to_owned)
            .collect()
    }

    fn edited_checks(
        &self,
        ctx: &Context,
        from: &Commit,
        to: &Commit,
        checks: &[TipCheck],
    ) -> Option<HashSet<CheckName>> {
        let changed = changed_paths(ctx, from, to)
            .inspect_err(|error| eprintln!("ignite: tip {to}: no changed paths: {error}"))
            .ok()?;
        let index = ChangedPaths::new(&changed);
        let names = checks.iter().map(|check| &check.check);
        Some(names.filter(|name| edited(name, &index)).cloned().collect())
    }

    fn costly_listings(&self) -> BTreeSet<String> {
        self.checks.costly_listings()
    }

    fn listed_whole_at(&self, family: &str) -> Option<ignite_core::time::Timestamp> {
        self.checks.listed_whole_at(family)
    }

    fn changed_paths(&self, ctx: &Context, from: &Commit, to: &Commit) -> Result<Vec<String>> {
        changed_paths(ctx, from, to)
    }

    fn after_master_families(&self) -> std::collections::BTreeSet<String> {
        self.checks.after_master_families()
    }

    /// The paths the commits after `from` changed, read with git, and the hub's record of each
    /// check, in a landing tree at `to`. A failure is logged and leaves the round unbudgeted.
    fn scoring(
        &self,
        ctx: &Context,
        from: &Commit,
        to: &Commit,
        checks: &[&TipCheck],
    ) -> Option<Scoring> {
        let scored = changed_paths(ctx, from, to).and_then(|changed| {
            let named: Vec<_> = checks
                .iter()
                .map(|c| (c.check.clone(), c.family.clone(), c.key.platform))
                .collect();
            self.at(ctx, to, &[], |tree| {
                self.checks.scoring(ctx, tree, &changed, &named)
            })?
        });
        scored
            .inspect_err(|error| {
                eprintln!("ignite: tip {to}: checks not scored, all run before master: {error}");
            })
            .ok()
    }

    /// The first-parent commits between the two, grouped by the ticket whose landing the hub
    /// recorded for each.
    fn landings(&self, ctx: &Context, from: &Commit, to: &Commit) -> Result<Vec<TipLanding>> {
        ticketed_landings(ctx, ignite_git::changed::commits(&ctx.repo, from, to)?)
    }

    fn proven_checks(
        &self,
        rules: &ignite_core::config::Rules,
    ) -> std::collections::BTreeSet<CheckName> {
        self.checks.proven_checks(rules)
    }
}

/// Every path a commit after `from`, up to `to`, changed, sorted.
fn changed_paths(ctx: &Context, from: &Commit, to: &Commit) -> Result<Vec<String>> {
    let commits = ignite_git::changed::commits(&ctx.repo, from, to)?;
    let mut changed: Vec<String> = commits.into_iter().flat_map(|c| c.paths).collect();
    changed.sort();
    changed.dedup();
    Ok(changed)
}

/// Compare the immutable cut with the hub's original receipt groups. Later
/// staging receipts and train-only repairs never become members on a retry.
pub(super) fn check_cut(
    ctx: &Context,
    response: &ignite_core::tipround::shared::train::Response,
    master: &Commit,
    history: &[Commit],
) -> Result<()> {
    let invalid = || Error::Conflict("the train cut does not match the landing receipts".into());
    let record = response.status.active.as_ref().ok_or_else(invalid)?;
    let end = history
        .iter()
        .position(|sha| sha == &record.cut)
        .ok_or_else(invalid)?;
    if &record.expected_master != master
        || !ctx.git.is_ancestor(master, &record.cut)?
        || response.groups.is_empty()
        || response.groups.iter().any(|group| {
            group.commits.last() != Some(&group.receipt) || group.accepted_at > record.cutoff
        })
        || history[..=end]
            .iter()
            .filter(|sha| Some(*sha) != response.joined.as_ref())
            .ne(response.groups.iter().flat_map(|group| &group.commits))
    {
        return Err(invalid());
    }
    Ok(())
}

/// Groups `commits`, oldest first, into landings by the ticket the hub says landed each one, and
/// by when it landed. A ticket that was reopened can land twice in a row, and each landing has
/// a receipt of its own: joining the two would make one landing that spans two of a train's
/// groups, which `cut_landings` refuses.
///
/// Each commit no landing recorded, such as a push by hand, is a landing of its own with no
/// ticket.
///
/// Grouping a run of unrecorded commits into one landing made a culprit search see one
/// candidate where there were dozens: the commits pushed before the hub recorded landings were
/// all blamed at once, with nothing run, and the regression ticket named the tip as the first
/// bad commit.
pub fn ticketed_landings(ctx: &Context, commits: Vec<CommitPaths>) -> Result<Vec<TipLanding>> {
    let shas: Vec<Commit> = commits.iter().map(|c| c.commit.clone()).collect();
    let owners: HashMap<Commit, LandedCommit> = ctx
        .hub
        .landed_commits(&shas)?
        .into_iter()
        .map(|landed| (landed.commit.clone(), landed))
        .collect();
    let owner = |i: usize| owners.get(&shas[i]).map(|l| (&l.ticket, l.landed_at));
    let ends: Vec<Commit> = (0..shas.len())
        .filter(|&i| i + 1 == shas.len() || owner(i).is_none() || owner(i) != owner(i + 1))
        .map(|i| shas[i].clone())
        .collect();
    Ok(ignite_git::changed::group(commits, &ends)
        .into_iter()
        .map(|landing| {
            let owner = landing.commits.last().and_then(|c| owners.get(c));
            TipLanding {
                ticket: owner.map(|landed| landed.ticket.clone()),
                gated_base: owner.and_then(|landed| landed.gated_base.clone()),
                commits: landing.commits,
                paths: landing.paths,
            }
        })
        .collect())
}

/// How a tip round runs checks. Before `master` moves, the round's builds and commands may draw
/// on the cores the machine keeps for tip work (`Reserve::TipRound`), so that agents holding
/// every other core cannot hold `master` back. So do culprit searches and reverts
/// (`TipVerifier::probe`), which the tip loop waits for. Checks past the budget, after `master`
/// moves, take free cores like any other `tip` work.
fn options(rerun: bool, pre_move: bool) -> RunOptions {
    RunOptions {
        verb: "tip".to_owned(),
        class: Class::Tip,
        stage: if pre_move {
            RunStage::TipBefore
        } else {
            RunStage::TipAfter
        },
        rerun,
        ticket: None,
        session: None,
        reserve: pre_move.then_some(Reserve::TipRound),
    }
}

/// Each check's outcome from a run. A check that a failed build kept from running names the
/// product its own family needs that failed, so the round reports each build once instead of
/// once for each of its checks. `needs` lists the products of each family.
///
/// A check of a family in `builds` (declared `builds = true`) whose product failed to build
/// because the source does not compile fails, with the build's output, instead of waiting on
/// the build. On 2026-12-09 two landings that each compiled alone left `staging` with an array
/// of seven entries holding eight. Every build check waited on the failed build, so each round
/// waited instead of failing, and the broken-build revert, which only a failed build check
/// starts, never ran: `staging` did not compile for 90 minutes until a worker fixed it by hand.
/// A build the machine failed (one that never started, ran out of disk or memory, or was
/// ended) still waits, since the same inputs may build on the next try
/// (see `crate::build::repair::source_error`).
pub(super) fn tip_runs(
    run: &CheckRun,
    needs: &HashMap<String, Vec<String>>,
    builds: &HashSet<String>,
) -> Vec<TipRun> {
    let failed: HashMap<_, _> = run
        .failed_keys
        .iter()
        .map(|key| (&key.check, key))
        .collect();
    let build_of = |check: &CheckName| -> Option<(String, String)> {
        let products = needs.get(check.family()).map_or_default(Vec::as_slice);
        let found = products
            .iter()
            .find_map(|p| run.build_failures.iter().find(|(failed, _)| failed == p));
        // A family the manifest no longer names still waits on a failed build.
        let found = found.or_else(|| run.build_failures.first().filter(|_| products.is_empty()));
        found.map(|(product, output)| (product.clone(), output.to_string_lossy().into_owned()))
    };
    run.outcomes
        .iter()
        .map(|&(ref check, outcome)| {
            let check = check.clone();
            let failure = run.failures.iter().find(|f| f.check == check);
            let mut output = failure.and_then(|f| f.output.clone());
            let unbuilt = outcome == Outcome::Incomplete
                && failure.is_some_and(|f| f.message.as_deref() == Some(BUILD_FAILED));
            if unbuilt && let Some((product, build_output)) = build_of(&check) {
                if builds.contains(check.family())
                    && std::fs::read_to_string(&build_output)
                        .is_ok_and(|text| crate::build::repair::source_error(&text))
                {
                    return TipRun {
                        input_hash: run.input_hashes.get(&check).cloned(),
                        check,
                        advisory: None,
                        failure_key: None,
                        outcome: Outcome::Fail,
                        output: Some(build_output),
                        reason: None,
                        build: None,
                    };
                }
                return TipRun {
                    check,
                    input_hash: None,
                    advisory: None,
                    failure_key: None,
                    outcome,
                    output: Some(build_output),
                    reason: None,
                    build: Some(product),
                };
            }
            // An incomplete check always has a reason for the hub's ticket; one that never got
            // to run, for a failed build say, was not reported by a command.
            // A failure whose run saved no output file still has the message the check printed,
            // which the regression ticket quotes instead of an empty section.
            let failure_key = if outcome == Outcome::Fail {
                output = output.take().or(failure.and_then(|f| f.message.clone()));
                failed.get(&check).copied().cloned()
            } else {
                None
            };
            let reason = (outcome == Outcome::Incomplete).then(|| {
                output = output.take().or(failure.and_then(|f| f.message.clone()));
                failure
                    .and_then(|f| f.reason)
                    .unwrap_or(IncompleteReason::Unreported)
            });
            TipRun {
                input_hash: run.input_hashes.get(&check).cloned(),
                advisory: run.advisories.get(&check).cloned(),
                failure_key,
                check,
                outcome,
                output,
                reason,
                build: None,
            }
        })
        .collect()
}

/// The checks of a run that could not start, such as when no landing tree was free.
pub(super) fn not_run<'a>(
    checks: impl Iterator<Item = &'a CheckName>,
    error: &Error,
) -> Vec<TipRun> {
    checks
        .map(|check| TipRun {
            check: check.clone(),
            input_hash: None,
            advisory: None,
            failure_key: None,
            outcome: Outcome::Incomplete,
            output: Some(error.to_string()),
            reason: None,
            build: None,
        })
        .collect()
}

/// Calls `lease` with the seconds waited so far until it gives a landing tree, calling `nap`
/// between asks. It stops after [`TREE_WAIT_S`] by `clock`, with a conflict.
///
/// A family that found every landing tree busy used to give up at once, and its checks came
/// back incomplete with no reason, so the round waited on them and rested ten minutes before
/// it tried the tip again. After a killed tip round left two landing trees leased, the next
/// round ran one family of six and `master` stayed put.
fn wait_for_tree<T>(
    clock: &dyn Clock,
    mut lease: impl FnMut(f64) -> Result<Option<T>>,
    mut nap: impl FnMut(),
) -> Result<T> {
    let start = clock.now();
    loop {
        super::round::require_running()?;
        if let Some(tree) = lease(clock.now().seconds_since(start))? {
            return Ok(tree);
        }
        if clock.now().seconds_since(start) >= TREE_WAIT_S {
            return Err(Error::Conflict(
                "no landing tree became available for the check run".to_owned(),
            ));
        }
        crate::steps::step("waiting for an available landing tree");
        nap();
    }
}

mod copy_gate;
mod kept;

pub use copy_gate::CopyGates;
pub use kept::RoundTree;

#[cfg(test)]
mod tests;
