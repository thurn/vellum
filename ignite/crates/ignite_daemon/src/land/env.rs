//! What a landing needs besides the traits in [`Context`]: the machine's build trees
//! ([`LandTrees`]) and the gate ([`LandGate`]), with their real implementations over
//! [`Trees`] and [`Checks`]. Tests replace both with fakes.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ignite_core::config::Os;
use ignite_core::ids::{CheckName, Commit, Handle, SessionId, TicketId, TreeId};
use ignite_core::inputs::ChangedPaths;
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{CheckFix, ResultKey, Verdict, VerdictKey, protected_ref};
use ignite_core::time::Timestamp;
use ignite_core::traits::{Error, Result};
use ignite_git::{push, refs, save};

use super::both_sides::Sides;
use super::stale::ReadPaths;
use crate::checks::{Carried, CheckRun, Excused, GateHistory, GateRun, RunOptions};
use crate::server::Context;
use crate::trees::{self, Trees};

mod checks_gate;
pub(super) mod output;
pub use checks_gate::ChecksGate;

/// A ticket tree and who holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TicketTree {
    pub tree: TreeId,
    pub path: PathBuf,
    pub ticket: TicketId,
    pub session: Option<SessionId>,
    /// The ticket's branch, which the tree must have checked out.
    pub branch: Option<String>,
}

/// The tree a gate runs in: the ticket tree, or a landing tree checked out at the rebased
/// commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateTree {
    pub tree: TreeId,
    pub path: PathBuf,
}

/// Withdraws a wait registered by [`LandTrees::lease_landing_for_replay`] when the waiter stops
/// waiting without a tree, whether from a stop, a timeout, an error or a panic.
pub(crate) struct WaitGuard<'a> {
    pub trees: &'a dyn LandTrees,
    pub holder: &'a str,
    /// Whether a wait may be registered now.
    pub active: bool,
}

impl Drop for WaitGuard<'_> {
    fn drop(&mut self) {
        if self.active {
            let _ = self.trees.cancel_landing_wait(self.holder);
        }
    }
}

/// The build trees, as a landing uses them.
pub trait LandTrees: Send + Sync {
    /// A current admission reading for a lane successor. `Err` leaves the successor ready for
    /// regular dispatch, while `Ok(None)` preserves the behavior of callers without a daemon.
    fn dispatch_pressure(
        &self,
    ) -> Result<Option<ignite_core::dispatch_pressure::DispatchPressure>> {
        Ok(None)
    }

    /// A handoff must refer to the original lease, even across a process restart.
    fn lease_stamp(&self, tree: &TreeId) -> Result<String>;
    fn continuation(&self, tree: &TreeId) -> Result<crate::trees::continuation::Lease>;
    fn transfer(
        &self,
        from: &TicketId,
        stack: &crate::trees::continuation::Stack,
        bundle: bool,
    ) -> Result<()>;
    /// Ends the stack lease and leaves the tree an ordinary lease of `ticket` on `branch`.
    fn end_stack(
        &self,
        stack: &crate::trees::continuation::Stack,
        ticket: &TicketId,
        branch: &str,
    ) -> Result<()>;
    /// Saves both stack branches in `path` to their tickets' saved branches, and names them.
    fn save_stack(
        &self,
        stack: &crate::trees::continuation::Stack,
        path: &Path,
    ) -> Result<Vec<String>>;
    /// The ticket tree `tree` and its ticket; `None` when no ticket holds it.
    fn ticket_tree(&self, tree: &TreeId) -> Result<Option<TicketTree>>;
    /// The branch checked out in `path`; `None` for a detached `HEAD`.
    fn branch(&self, path: &Path) -> Result<Option<String>>;
    /// The commit checked out in `path`.
    fn head(&self, path: &Path) -> Result<Commit>;
    /// The files in `path` that are neither committed nor ignored.
    fn uncommitted(&self, path: &Path) -> Result<Vec<String>>;
    /// The commits after `from` up to `to`, oldest first.
    fn commits(&self, path: &Path, from: &Commit, to: &Commit) -> Result<Vec<Commit>>;
    /// First-parent commits since `from` and the paths each changed.
    fn commit_paths(
        &self,
        path: &Path,
        from: &Commit,
        to: &Commit,
    ) -> Result<Vec<ignite_git::changed::CommitPaths>> {
        ignite_git::changed::commits(path, from, to)
    }
    /// The subject lines of the commits after `from` up to `to`, oldest first.
    fn subjects(&self, path: &Path, from: &Commit, to: &Commit) -> Result<Vec<String>>;
    /// Whether `ancestor` is in the history of `descendant`, as `path`'s repository sees it.
    fn is_ancestor(&self, path: &Path, ancestor: &Commit, descendant: &Commit) -> Result<bool>;
    /// Leases a free landing tree checked out at `at`; `None` when every one is busy. Asked
    /// again by a landing that holds a tree, it returns that tree checked out at `at`, so the
    /// landing's next pass builds only what changed since its last.
    fn lease_landing(&self, holder: &str, at: &Commit) -> Result<Option<GateTree>> {
        self.lease_landing_keeping(holder, at, 0)
    }
    /// Leases a landing tree while leaving at least `keep_free` other trees available.
    fn lease_landing_keeping(
        &self,
        holder: &str,
        at: &Commit,
        keep_free: usize,
    ) -> Result<Option<GateTree>>;
    /// Leases a free landing tree checked out at `at` for work that needs `products`, such as a
    /// tip family, preferring the tree that built the most of them nearest `at` (see
    /// [`Trees::lease_landing_for_products`]); `None` when every one is busy.
    fn lease_landing_for_products(
        &self,
        holder: &str,
        at: &Commit,
        _products: &[String],
    ) -> Result<Option<GateTree>> {
        self.lease_landing(holder, at)
    }
    /// [`LandTrees::lease_landing_for_products`] while more than `keep_free` other trees stay
    /// free, so that a landing still finds one.
    fn lease_landing_for_products_keeping(
        &self,
        holder: &str,
        at: &Commit,
        _products: &[String],
        keep_free: usize,
    ) -> Result<Option<GateTree>> {
        self.lease_landing_keeping(holder, at, keep_free)
    }
    /// Leases a free landing tree checked out at `at` for a waiting replay, preferring the tree
    /// that built the most of `products` nearest `at`. When every tree is busy, registers a live
    /// waiter so fresh background work yields the next released tree.
    fn lease_landing_for_replay(
        &self,
        holder: &str,
        at: &Commit,
        products: &[String],
    ) -> Result<Option<GateTree>> {
        if products.is_empty() {
            self.lease_landing(holder, at)
        } else {
            self.lease_landing_for_products(holder, at, products)
        }
    }
    /// Whether every landing tree this lends is the ticket's own checkout, as in a cloud
    /// container. No other landing waits for it, so a landing keeps it at the replayed commit
    /// from one pass to the next. Giving it back would check out the ticket's branch, and the
    /// next pass would write again every file that landed since the change's base. Cargo reads
    /// those files' new modification times as edits, and compiles their crates again.
    fn lends_only_tree(&self) -> bool {
        false
    }
    /// Withdraws a pending replay wait registered by [`LandTrees::lease_landing_for_replay`].
    fn cancel_landing_wait(&self, _holder: &str) -> Result<()> {
        Ok(())
    }
    /// Whether a live replay waits for a landing tree (see
    /// [`LandTrees::lease_landing_for_replay`]).
    fn replay_waits(&self) -> bool {
        false
    }
    /// Non-free landing trees and their current holders, for timeout diagnostics.
    fn landing_holders(&self) -> Result<Vec<String>> {
        Ok(Vec::new())
    }
    /// Copies into the ticket tree `tree`, checked out at `at` for a gate, another tree's build
    /// when it leaves strictly less to compile at `at` than the tree's own, which matches
    /// `built` (see [`Trees::seed_for_gate`]). Returns a line saying what was copied, or `None`
    /// when nothing was.
    fn seed_for_gate(
        &self,
        _tree: &TreeId,
        _built: &Commit,
        _at: &Commit,
        _outputs: &[String],
    ) -> Option<String> {
        None
    }
    /// The commit the ticket tree `tree`'s builds match, from its recorded builds (see
    /// [`Trees::ticket_built`]); `None` when it has no record.
    fn ticket_built(&self, _tree: &TreeId) -> Result<Option<Commit>> {
        Ok(None)
    }
    /// Frees a landing tree; `built_at` is the commit its builds now match.
    fn release_landing(&self, tree: &TreeId, built_at: Option<&Commit>) -> Result<()>;
    /// Whether a landing that changes `change` builds less at `head` in its ticket tree, whose
    /// build matches `built`, than in any free landing tree (see [`Trees::ticket_builds_less`]).
    /// Never when `built` is unknown.
    fn ticket_builds_less(
        &self,
        _ticket: &TreeId,
        _built: Option<&Commit>,
        _head: &Commit,
        _change: &[String],
    ) -> Result<bool> {
        Ok(false)
    }
    /// Frees a ticket tree after its landing, parked at `park_at`. `caller` is the client's
    /// process, which is spared with its ancestors when the tree's processes are ended.
    fn release_ticket(&self, tree: &TreeId, park_at: &Commit, caller: Option<u32>) -> Result<()>;
    /// Deletes the remote branch that held the ticket's work saved at a release.
    fn delete_saved(&self, ticket: &TicketId) -> Result<()>;
    /// Pushes `commit`, of the repository at `path`, to the ref of `ticket`'s protected landing,
    /// where every machine can fetch it (see [`super::protection`]).
    fn publish_protected(&self, path: &Path, ticket: &TicketId, commit: &Commit) -> Result<()>;
    /// Deletes that ref.
    fn withdraw_protected(&self, ticket: &TicketId) -> Result<()>;
}

/// What one check did in [`LandGate::run_checks`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckVerdict {
    pub check: CheckName,
    pub outcome: Outcome,
    /// The tree has no such check, so it was not run: the change being compared adds it or
    /// renamed it. Only a run of named checks on `staging` says so.
    pub absent: bool,
    /// The result key of a confirmed failure, including any reads learned during its run.
    pub failed_key: Option<ResultKey>,
    /// The operating system the check's result is keyed to, for a check that is not portable.
    pub platform: Option<Os>,
    /// The paths the check reads, for selecting candidate landings.
    pub inputs: Vec<String>,
    /// Extra patterns from the check's listing, when its completed result can prove that it
    /// reads the same inputs on a newer base. An empty list means it has no extra patterns.
    pub comparison_patterns: Option<Arc<[String]>>,
    /// What a failure said: where, its message and the end of its output.
    pub output: String,
    /// The check is incomplete because a product it needs failed to build: for a family
    /// declared `builds = true`, the code does not compile.
    pub build_failed: bool,
    /// The compiler errors of that build (see `super::build_errors`). Empty when they are not
    /// known, and then the failure is never taken for the same one as another tree's.
    pub compile_errors: BTreeSet<String>,
    /// The older `staging` commit where another landing saw this failure, when it was not run at
    /// the commit compared. `failed_key` is then the check's key at that older commit.
    pub seen_at: Option<Commit>,
    /// How many milliseconds after its recheck began the check was done, with the listing and the
    /// builds it shares with other families. 0 when this was not measured.
    pub took_ms: u64,
}

/// The landing gate.
pub trait LandGate: Send + Sync {
    /// Update the claim's durable history and return the failures to credit
    /// on landing. Scripted gates need no persistent storage.
    fn gate_history(
        &self,
        _options: &RunOptions,
        _failed: &[CheckName],
        _baseline: &[CheckName],
    ) -> Vec<CheckName> {
        Vec::new()
    }

    /// Runs the always set and the gate in `tree` as it is, judging again only the families
    /// `carried` does not carry over from an earlier pass that passed, and leaving out the
    /// checks in `excused` as known to fail.
    fn run(
        &self,
        ctx: &Context,
        tree: &GateTree,
        options: &RunOptions,
        carried: Option<&Carried>,
        excused: &Excused,
    ) -> GateRun;
    /// Runs the gate, reusing check-history scoring records in `history` across planning and
    /// recheck passes of one landing.
    fn run_with_history(
        &self,
        ctx: &Context,
        tree: &GateTree,
        options: &RunOptions,
        carried: Option<&Carried>,
        excused: &Excused,
        preparation: crate::checks::GatePreparation<'_>,
    ) -> GateRun {
        if let Some(seed) = preparation.seed {
            seed(&[]);
        }
        self.run(ctx, tree, options, carried, excused)
    }
    /// Judges only the held `checks` to restore and authoritatively lists only `retire_families`
    /// to confirm explicit check retirements, without running unrelated families or builds. On a
    /// replay it adds what `checks` read to `reads` before any of them runs, as
    /// [`LandGate::run_replay`] does.
    fn verify_held(
        &self,
        ctx: &Context,
        tree: &GateTree,
        checks: &[CheckName],
        retire_families: &[String],
        options: &RunOptions,
        reads: Option<&ReadPaths>,
    ) -> CheckRun;
    /// Lets the passes of `ticket`'s landing that run outside the gate, such as a replay, use
    /// what `history` has read, for as long as the landing holds it.
    fn share_history(&self, _ticket: &TicketId, _history: &Arc<GateHistory>) {}
    /// Records that the landing of `options.session` was refused because the results of
    /// `checks` at the tip could not be found or run, so that the daemon can stop starting
    /// tickets into that failure (see `dispatchd_shared`).
    fn tip_unknown(&self, _checks: &[CheckName], _options: &RunOptions) {}
    /// Runs `checks` in `tree` as it is, each from the result cache where it can be, with the
    /// immediate rerun of a failure. A check the manifests no longer declare has no verdict. A
    /// check that could not run because the tree could not be read, or its family could not be
    /// listed, is incomplete, with the reason as its output.
    fn run_checks(
        &self,
        ctx: &Context,
        tree: &GateTree,
        checks: &[CheckName],
        options: &RunOptions,
    ) -> Vec<CheckVerdict>;
    /// Runs `checks` alone in `tree`, as `ignite test <checks>` would, building only the
    /// products they need, before the landing's full gate (see `super::recheck_first`). A check
    /// whose family the gate's scope of the change leaves out is left out. By default every
    /// check runs, through [`LandGate::run_checks`].
    fn recheck(
        &self,
        ctx: &Context,
        tree: &GateTree,
        checks: &[CheckName],
        options: &RunOptions,
    ) -> CheckRun {
        super::recheck_first::run_of(&self.run_checks(ctx, tree, checks, options))
    }
    /// Runs `checks`, which need no build, in `tree` before the gate starts, as
    /// [`LandGate::run_checks`] does. A landing asks this of checks it may refuse on at once.
    fn run_before_building(
        &self,
        ctx: &Context,
        tree: &GateTree,
        checks: &[CheckName],
        options: &RunOptions,
    ) -> Vec<CheckVerdict> {
        self.run_checks(ctx, tree, checks, options)
    }

    /// Runs any `early = true` always-set families (such as source rules or Clippy) whose checks
    /// are not in `already` or `excused`, before a landing retry starts heavier recheck builds.
    fn recheck_early_prepass(
        &self,
        _ctx: &Context,
        _tree: &GateTree,
        _options: &RunOptions,
        _already: &[CheckName],
        _excused: &Excused,
    ) -> CheckRun {
        CheckRun::default()
    }
    /// Runs any no-build always-set pre-pass families (such as source, format, or lint rules)
    /// that were not in `already`, after a repair recheck has already failed, so one refusal
    /// reports every cheap failure together without lengthening passing rechecks.
    fn recheck_cheap_prepass(
        &self,
        _ctx: &Context,
        _tree: &GateTree,
        _options: &RunOptions,
        _already: &[CheckName],
        _excused: &Excused,
    ) -> CheckRun {
        CheckRun::default()
    }
    /// [`LandGate::run_checks`] for `checks` and for every check of each of `families`, in one
    /// run; with `both`, only for the checks of `families` whose inputs both sides touch (see
    /// [`crate::land::both_sides`]) and, of a family that is not a build family, only those the
    /// change names for its replay ([`LandGate::replayed_gate_families`]). A family this machine does not run gives no verdicts.
    fn run_checks_and_families(
        &self,
        ctx: &Context,
        tree: &GateTree,
        checks: &[CheckName],
        families: &[String],
        both: Option<&Sides>,
        options: &RunOptions,
    ) -> Vec<CheckVerdict>;
    /// [`LandGate::run_checks_and_families`] for a replay with these `sides`, which adds what the
    /// listed checks read to `reads` before any of them runs (see [`crate::land::stale`]). Checks
    /// in `skip` already have a valid passing verdict from an earlier pass and are not run again.
    #[allow(clippy::too_many_arguments)]
    fn run_replay(
        &self,
        ctx: &Context,
        tree: &GateTree,
        checks: &[CheckName],
        families: &[String],
        sides: &Sides,
        skip: &HashSet<CheckName>,
        options: &RunOptions,
        reads: &ReadPaths,
    ) -> Vec<CheckVerdict>;
    /// What `rustc --version` answers in the checkout at `path`; `None` from a gate without real
    /// trees.
    fn compiler(&self, _path: &Path) -> Result<Option<String>> {
        Ok(None)
    }
    /// The families this machine runs that are declared `builds = true`, whose checks fail when
    /// the code does not compile, each with the products it needs.
    fn build_families(&self) -> BTreeMap<String, Vec<String>> {
        BTreeMap::new()
    }
    /// The families this machine runs with checks that a replay of a change to `changed` runs
    /// again by name (`gate_inputs_run_on_replay`).
    fn replayed_gate_families(&self, _changed: &[String]) -> Vec<String> {
        Vec::new()
    }
    /// The products that any of `families` needs, whether or not the family is declared
    /// `builds = true`, sorted and without repeats, so a landing can lease the landing tree that
    /// already built most of them.
    fn family_products(&self, _families: &[String]) -> Vec<String> {
        Vec::new()
    }
    /// Runs every check of one family in `tree` as it is, each from the result cache where it
    /// can be. A family the manifests do not declare is incomplete.
    fn run_family(
        &self,
        ctx: &Context,
        tree: &GateTree,
        family: &str,
        options: &RunOptions,
        history: &Arc<GateHistory>,
    ) -> CheckRun;
    /// The fixes the hub recorded for `check` (`GET /checks/fix-outcomes?check=`): none by
    /// default, and none when the hub cannot be asked.
    fn fixes(&self, check: &CheckName) -> Vec<CheckFix> {
        let _ = check;
        Vec::new()
    }
    /// Each failure of an edited package reports all of its diagnostics.
    fn package_check(&self, check: &CheckName) -> bool;

    /// Whether `changed`, the files a change edits, hold the file of `check` itself.
    fn edits(&self, check: &CheckName, changed: &ChangedPaths) -> bool {
        crate::checks::edited(check, changed)
    }
    /// Whether commits that edit `landed` may change the result key of `check` without touching
    /// a path it hashed (see `crate::checks::rekeyed`): not from a gate without real manifests.
    fn may_rekey(&self, _ctx: &Context, _check: &CheckName, _landed: &[String]) -> bool {
        false
    }
    /// Whether the baseline comparison needs a new input proof after these edits.
    fn comparison_may_rekey(&self, ctx: &Context, check: &CheckName, landed: &[String]) -> bool {
        self.may_rekey(ctx, check, landed)
    }
    /// The verdict stored under `key`: the hub's, or with the default body only the hub's; the
    /// machine's gate also looks in its local database (see [`crate::verdicts::find`]).
    fn verdict(&self, ctx: &Context, key: &VerdictKey) -> Option<Verdict> {
        let found = ctx.hub.verdict(key).ok().flatten();
        found.filter(|verdict| verdict.key == *key)
    }
    /// Stores the verdict that `gated`, a gate that passed in `tree` at `head`, earned under
    /// `key`: at the hub, and for the machine's gate in its local database as well.
    fn remember(
        &self,
        ctx: &Context,
        tree: &GateTree,
        key: VerdictKey,
        head: Commit,
        gated: &GateRun,
    ) -> Result<()> {
        let _ = tree;
        ctx.hub.store_verdict(&Verdict {
            key,
            head,
            machine: ctx.machine.as_str().to_owned(),
            passed_at: ctx.clock.now(),
            families: gated.scoped.clone(),
            left_to_tip: u32::try_from(gated.left).unwrap_or(u32::MAX),
            always_not_run: Vec::new(),
            deferred_builds: gated.deferred_builds.clone(),
            displaced_catches: gated.displaced_catches.clone(),
        })
    }
    /// When the landing's handle began. A daemon restart that cuts a landing off runs it again
    /// under the same handle, so this is earlier than the run's own start when one did.
    fn began(&self, handle: &Handle) -> Option<Timestamp> {
        let _ = handle;
        None
    }
}

/// [`LandTrees`] over the machine's [`Trees`] and `git`.
#[derive(Clone, Debug)]
pub struct MachineTrees {
    pub trees: Trees,
}

impl LandTrees for MachineTrees {
    fn lease_stamp(&self, tree: &TreeId) -> Result<String> {
        self.trees.lease_stamp(tree)
    }
    fn continuation(&self, tree: &TreeId) -> Result<crate::trees::continuation::Lease> {
        self.trees.continuation(tree)
    }
    fn transfer(
        &self,
        from: &TicketId,
        stack: &crate::trees::continuation::Stack,
        bundle: bool,
    ) -> Result<()> {
        self.trees.transfer(from, stack, bundle)
    }
    fn end_stack(
        &self,
        stack: &crate::trees::continuation::Stack,
        ticket: &TicketId,
        branch: &str,
    ) -> Result<()> {
        self.trees.end_stack(stack, ticket, branch)
    }
    fn save_stack(
        &self,
        stack: &crate::trees::continuation::Stack,
        path: &Path,
    ) -> Result<Vec<String>> {
        let saved = self.trees.save_stack(stack, path)?;
        Ok(saved.into_iter().map(|(_, saved)| saved.branch).collect())
    }
    fn ticket_tree(&self, tree: &TreeId) -> Result<Option<TicketTree>> {
        let status = self.trees.status()?;
        let Some(row) = status
            .trees
            .into_iter()
            .find(|row| row.tree == *tree && row.kind == trees::Kind::Ticket)
        else {
            return Ok(None);
        };
        if row.state != "leased" {
            return Ok(None);
        }
        let Some(ticket) = row.ticket else {
            return Ok(None);
        };
        let invalid = |e: ignite_core::ids::IdError| Error::Invalid(e.to_string());
        Ok(Some(TicketTree {
            tree: row.tree,
            path: row.path,
            ticket: TicketId::new(ticket).map_err(invalid)?,
            session: row
                .session
                .map(SessionId::new)
                .transpose()
                .map_err(invalid)?,
            branch: row.branch.map(|name| {
                name.trim_start_matches("bundle:")
                    .trim_start_matches("train:")
                    .trim_start_matches("stack:ready:")
                    .to_owned()
            }),
        }))
    }

    fn branch(&self, path: &Path) -> Result<Option<String>> {
        refs::branch(path)
    }

    fn head(&self, path: &Path) -> Result<Commit> {
        refs::head(path)
    }

    fn uncommitted(&self, path: &Path) -> Result<Vec<String>> {
        save::uncommitted(path)
    }

    fn commits(&self, path: &Path, from: &Commit, to: &Commit) -> Result<Vec<Commit>> {
        refs::commits_between(path, from, to)
    }

    fn subjects(&self, path: &Path, from: &Commit, to: &Commit) -> Result<Vec<String>> {
        refs::subjects_between(path, from, to)
    }

    fn is_ancestor(&self, path: &Path, ancestor: &Commit, descendant: &Commit) -> Result<bool> {
        refs::is_ancestor(path, ancestor, descendant)
    }

    /// Leases the tree under the handle of the verb asking, when it has one, so that a restarted
    /// daemon keeps the tree for that verb when it runs it again (see [`Trees::lease_landing_for`]).
    fn lease_landing_keeping(
        &self,
        holder: &str,
        at: &Commit,
        keep_free: usize,
    ) -> Result<Option<GateTree>> {
        let owner = crate::steps::current().and_then(|activity| activity.handle());
        let lease = self
            .trees
            .lease_landing_keeping(holder, owner.as_ref(), at, keep_free)?;
        Ok(lease.map(|lease| GateTree {
            tree: lease.tree,
            path: lease.path,
        }))
    }

    fn lease_landing_for_products(
        &self,
        holder: &str,
        at: &Commit,
        products: &[String],
    ) -> Result<Option<GateTree>> {
        self.lease_landing_for_products_keeping(holder, at, products, 0)
    }

    fn lease_landing_for_products_keeping(
        &self,
        holder: &str,
        at: &Commit,
        products: &[String],
        keep_free: usize,
    ) -> Result<Option<GateTree>> {
        let owner = crate::steps::current().and_then(|activity| activity.handle());
        let lease = self.trees.lease_landing_for_products(
            holder,
            owner.as_ref(),
            at,
            products,
            keep_free,
        )?;
        Ok(lease.map(|lease| GateTree {
            tree: lease.tree,
            path: lease.path,
        }))
    }

    fn lease_landing_for_replay(
        &self,
        holder: &str,
        at: &Commit,
        products: &[String],
    ) -> Result<Option<GateTree>> {
        let owner = crate::steps::current().and_then(|activity| activity.handle());
        let lease = self
            .trees
            .lease_landing_for_replay(holder, owner.as_ref(), at, products)?;
        Ok(lease.map(|lease| GateTree {
            tree: lease.tree,
            path: lease.path,
        }))
    }

    fn cancel_landing_wait(&self, holder: &str) -> Result<()> {
        let owner = crate::steps::current().and_then(|activity| activity.handle());
        self.trees.cancel_landing_wait(holder, owner.as_ref());
        Ok(())
    }

    fn replay_waits(&self) -> bool {
        self.trees.replay_waits()
    }

    fn landing_holders(&self) -> Result<Vec<String>> {
        self.trees.landing_holders()
    }

    fn release_landing(&self, tree: &TreeId, built_at: Option<&Commit>) -> Result<()> {
        self.trees.release_landing(tree, built_at)
    }

    fn ticket_built(&self, tree: &TreeId) -> Result<Option<Commit>> {
        self.trees.ticket_built(tree)
    }

    fn seed_for_gate(
        &self,
        tree: &TreeId,
        built: &Commit,
        at: &Commit,
        outputs: &[String],
    ) -> Option<String> {
        self.trees
            .seed_for_gate(tree, built, at, outputs)
            .map(|seeded| seeded.describe(at))
    }

    fn ticket_builds_less(
        &self,
        ticket: &TreeId,
        built: Option<&Commit>,
        head: &Commit,
        change: &[String],
    ) -> Result<bool> {
        match built {
            Some(built) => self.trees.ticket_builds_less(ticket, built, head, change),
            None => Ok(false),
        }
    }

    /// A landed tree has no work left to save (the landing refused stray files), so it is reset
    /// without the save that [`Trees::release`] pushes to the ticket's saved branch.
    fn release_ticket(&self, tree: &TreeId, park_at: &Commit, caller: Option<u32>) -> Result<()> {
        self.trees
            .release_unsaved(tree, park_at, caller)
            .map(|_| ())
    }

    fn delete_saved(&self, ticket: &TicketId) -> Result<()> {
        let config = self.trees.config();
        push::delete(&config.repo, &config.remote, &config.save_branch(ticket))
    }

    fn publish_protected(&self, path: &Path, ticket: &TicketId, commit: &Commit) -> Result<()> {
        push::overwrite(
            path,
            &self.trees.config().remote,
            commit,
            &protected_ref(ticket),
        )
    }

    fn withdraw_protected(&self, ticket: &TicketId) -> Result<()> {
        let config = self.trees.config();
        push::delete(&config.repo, &config.remote, &protected_ref(ticket))
    }
}

impl CheckVerdict {
    /// A fleet verdict confirms the base inputs only. Before reporting a package
    /// failure as shared, compare the diagnostics on the two trees locally.
    pub(super) fn different_diagnostics(
        &self,
        gate: &dyn LandGate,
        candidate: Option<&str>,
    ) -> bool {
        self.outcome == Outcome::Fail
            && gate.package_check(&self.check)
            && (self.output.is_empty()
                || self.output == crate::cache::FAILED_BEFORE
                || candidate != Some(self.output.as_str()))
    }
}
