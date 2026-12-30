//! The trees of a cloud session, whose container's checkout is its one tree (see
//! `crate::trees::checkout_only`), as claims and landing use them.
//!
//! The container may push no ref but a branch, and may delete none, because the provider's git
//! proxy refuses both. So a release sends the ticket's saved work to the hub as a git bundle,
//! which the hub's own machine pushes to the ticket's saved-work ref (as `crate::cloud_save`
//! does before tests and runs and after checks and refused landings), and nothing here deletes
//! the saved-work ref after a landing or a close: the hub's machine does that. Freeing the
//! checkout leaves its files and processes alone, since the session itself works there.
//!
//! Cloud preflight restores the mirror's packed build near the leased commit before
//! `ignite start` returns. The claim and checkout history entry come before preflight.
//!
//! After that, before each build that compiles, the tree takes a nearer pack if the mirror holds
//! one ([`Repack`]), so a gate after `ignite land` or `ignite sync` rebases the tree does not
//! compile every commit between the lease's pack and the new base.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use ignite_core::config::CloudPackConfig;

use ignite_core::ids::{Commit, Handle, SessionId, TicketId, TreeId};
use ignite_core::protocol::client::Request;
use ignite_core::traits::{Error, Result};
use ignite_git::unique::Unique;

use crate::claim::{Lease, Saved, TreeDesk};
use crate::cloud_hub::{BundleFailure, CloudHub};
use crate::cloud_protected::{Publisher, unpublished};
use crate::cloud_save::{lock_saves, receipt_path};
use crate::land::env::{GateTree, LandTrees, MachineTrees, TicketTree};
use crate::trees::{self, TreeLease, Trees};

/// [`TreeDesk`] of a cloud session: the machine's tree desk, saving through the hub.
pub struct CloudTreeDesk {
    pub inner: Arc<dyn TreeDesk>,
    pub trees: Trees,
    pub hub: Arc<CloudHub>,
    /// The integration branch, whose remote-tracking ref the bundle's commits start after.
    pub staging: String,
    /// The folder a bundle is written to while it is sent.
    pub scratch: std::path::PathBuf,
}

impl TreeDesk for CloudTreeDesk {
    fn lease(
        &self,
        ticket: &TicketId,
        session: &SessionId,
        tip: &Commit,
        build: crate::claim::BuildChoice,
        start: &Request,
    ) -> Result<Lease> {
        let _step = crate::steps::during("leasing the cloud checkout");
        self.inner.lease(ticket, session, tip, build, start)
    }

    /// Commits whatever the checkout holds as [`ignite_git::save`] does, and sends the commits
    /// the integration branch lacks to the hub as a bundle. The saved branch is the ref the hub
    /// pushed them to; it is empty when there was nothing to save.
    fn save(&self, tree: &TreeId, ticket: &TicketId) -> Result<Saved> {
        let config = self.trees.config();
        let path = self
            .trees
            .path(tree)
            .ok_or_else(|| Error::NotFound(format!("tree {tree}")))?;
        let message = format!("wip: {ticket} saved at release\n\n{}", trees::SAVED_TRAILER);
        let base = ignite_core::refname::tracking_ref(&config.remote, &self.staging);
        let _lock = lock_saves(&self.scratch, ticket)?;
        let receipt = receipt_path(&self.scratch, ticket);
        let file = self
            .scratch
            .join(format!("ignite-{ticket}-{}.bundle", std::process::id()));
        let bundled =
            ignite_git::save::bundle(&path, &config.save_branch(ticket), &message, &base, &file);
        let sent = match bundled {
            Ok(Some((saved, commits))) => {
                // As at a fleet release, a failed diff leaves the saved files empty rather than
                // failing a release whose work is about to be sent.
                let files = ignite_git::changed::since_fork(&path, &base, &saved.commit)
                    .unwrap_or_default();
                if saved.uncommitted.is_empty()
                    && std::fs::read_to_string(&receipt)
                        .is_ok_and(|head| head == saved.commit.as_str())
                {
                    // A refused command already sent this exact commit. Release still
                    // reports its paths so the hub can choose an eligible next worker.
                    Ok(Saved {
                        branch: saved.branch,
                        commits,
                        uncommitted: saved.uncommitted,
                        files,
                    })
                } else {
                    let _ = std::fs::remove_file(&receipt);
                    send(&self.hub, &file, saved, commits, files)
                }
            }
            Ok(None) => Ok(Saved::default()),
            Err(error) => Err(error),
        };
        let _ = std::fs::remove_file(&file);
        sent
    }

    fn save_for_recovery(
        &self,
        _tree: &TreeId,
        _ticket: &TicketId,
        _session: &SessionId,
        _still_orphaned: &dyn Fn() -> Result<bool>,
    ) -> Result<Option<Saved>> {
        Err(Error::Invalid(
            "a cloud session saves its work before tests and runs and at release, and its commits \
             after each check and each refused landing"
                .to_owned(),
        ))
    }

    fn reset(&self, tree: &TreeId, _caller: Option<u32>) -> Result<()> {
        self.trees.free_checkout(tree)
    }

    fn drop_saved(&self, _ticket: &TicketId) -> Result<()> {
        Ok(())
    }

    fn uncommitted(&self, tree: &TreeId) -> Result<Vec<String>> {
        self.inner.uncommitted(tree)
    }

    fn unlanded(
        &self,
        tree: &TreeId,
        branch: &str,
        promoted: Option<&Commit>,
    ) -> Result<Vec<String>> {
        let path = self
            .trees
            .path(tree)
            .ok_or_else(|| Error::NotFound(format!("tree {tree}")))?;
        let base = ignite_core::refname::tracking_ref(&self.trees.config().remote, &self.staging);
        ignite_git::refs::unlanded(&path, branch, &base, promoted)
    }

    fn unique_work(&self, tree: &TreeId, branch: &str, tip: &Commit) -> Result<Unique> {
        let path = self
            .trees
            .path(tree)
            .ok_or_else(|| Error::NotFound(format!("tree {tree}")))?;
        ignite_git::unique::unique_work(&path, branch, tip)
    }

    fn set_ticket(&self, tree: &TreeId, ticket: &TicketId) -> Result<()> {
        self.inner.set_ticket(tree, ticket)
    }

    fn base(&self, tree: &TreeId, tip: &Commit) -> Result<Commit> {
        self.inner.base(tree, tip)
    }
}

#[path = "cloud_pack_report.rs"]
mod pack_report;
#[cfg(test)]
pub(crate) use pack_report::pack_summary;
pub(crate) use pack_report::report;

/// Takes a nearer build pack into a cloud tree before a build that compiles
/// ([`Trees::refresh_cloud_pack`]), once for each commit the tree has checked out: the first
/// build of a command, and the first after `ignite land` or `ignite sync` rebases the tree.
/// The pack replacement waits for the verb's own commands that use the tree's build directories.
/// While another verb's command uses them, the build goes on from what the tree holds. So it does
/// when waiting would bring no pack that helps it.
pub struct Repack {
    trees: crate::trees::TreeBuildControl,
    /// The mirror's address (`[hub.mirror] url`).
    url: String,
    /// `[pool.cloud] repack_paths`.
    paths: Vec<String>,
    /// `[pool.cloud.packs.<kind>]`: on-demand extra build packs.
    packs: BTreeMap<String, CloudPackConfig>,
    /// The commit each tree had checked out when it last looked.
    looked: Mutex<HashMap<TreeId, Commit>>,
    /// The commit each tree had checked out when it last looked at each extra pack.
    looked_extra: Mutex<HashMap<(TreeId, String), Commit>>,
    /// The commit each tree had checked out at its last successful build since a pack, into a
    /// directory of the default pack.
    built: Mutex<HashMap<TreeId, Commit>>,
    /// The commit at which a build last went on although the mirror had a newer pack.
    passed: Mutex<HashMap<TreeId, Commit>>,
}

fn put(commits: &Mutex<HashMap<TreeId, Commit>>, tree: &TreeId, head: Commit) {
    let mut commits = commits.lock().unwrap_or_else(PoisonError::into_inner);
    commits.insert(tree.clone(), head);
}

fn target_matches_dir(target: &str, dir: &str) -> bool {
    let dir = dir.trim_end_matches('/');
    target == dir || target.starts_with(&format!("{dir}/"))
}

impl Repack {
    /// Runs before each build of `builds` that compiles, in the trees of `trees`.
    pub fn attach(
        builds: &crate::build::BuildManager,
        trees: &Trees,
        url: String,
        paths: Vec<String>,
        packs: BTreeMap<String, CloudPackConfig>,
    ) {
        let repack = Repack {
            trees: trees.build_control(),
            url,
            paths,
            packs,
            looked: Mutex::new(HashMap::new()),
            looked_extra: Mutex::new(HashMap::new()),
            built: Mutex::new(HashMap::new()),
            passed: Mutex::new(HashMap::new()),
        };
        builds.before_compiling(Box::new(repack));
    }

    /// Unpacks deferred `outside` folders and on-demand extra packs matching a family's
    /// `adapter_outputs` from the mirror at `url` right before a check family executes.
    pub fn attach_outside(
        checks: &crate::checks::Checks,
        trees: &Trees,
        config: &ignite_core::config::Config,
        manifest: &ignite_core::manifest::Manifest,
    ) {
        let url = config.hub.mirror.as_ref().map(|mirror| mirror.url.clone());
        let packs = config
            .pool
            .cloud
            .as_ref()
            .map_or_default(|cloud| cloud.packs.clone());
        let family_outputs: HashMap<String, Vec<String>> = manifest
            .families
            .iter()
            .filter(|(_, declared)| !declared.family.adapter_outputs.is_empty())
            .map(|(name, declared)| (name.clone(), declared.family.adapter_outputs.clone()))
            .collect();
        let control = trees.build_control();
        checks.before_family(Box::new(move |tree, family| {
            let Some(trees) = control.trees() else {
                return Ok(None);
            };
            if let Some(url) = url.as_deref()
                && let Some(outputs) = family_outputs.get(family)
            {
                for (kind, pack) in &packs {
                    let matched = outputs
                        .iter()
                        .find(|out| pack.dirs.iter().any(|dir| target_matches_dir(out, dir)));
                    if let Some(target) = matched {
                        let started = std::time::Instant::now();
                        report(
                            tree,
                            &trees.ensure_extra_cloud_pack(
                                tree,
                                url,
                                kind,
                                &pack.dirs,
                                &pack.repack_paths,
                                Some(target),
                                &trees::fetch_from_mirror,
                            ),
                            started,
                            &format!("unpacked {kind} from"),
                            false,
                        );
                    }
                }
            }
            let guard = trees.hold_outside_cache(tree, family)?;
            let Some(url) = url
                .as_deref()
                .filter(|_| trees.has_deferred_outside(tree, family))
            else {
                return Ok(guard);
            };
            let started = std::time::Instant::now();
            report(
                tree,
                &trees.unpack_cloud_outside(tree, url, family, &trees::fetch_from_mirror),
                started,
                &format!("unpacked {family} from"),
                false,
            );
            Ok(guard)
        }));
    }

    fn head(&self, tree: &TreeId) -> Option<Commit> {
        let path = self.trees.trees()?.path(tree)?;
        ignite_git::refs::head(&path).ok()
    }

    /// The extra pack that holds the directory `target`, with its kind.
    fn extra_pack(&self, target: &str) -> Option<(&String, &CloudPackConfig)> {
        self.packs
            .iter()
            .find(|(_, pack)| pack.dirs.iter().any(|dir| target_matches_dir(target, dir)))
    }

    fn before_build(&self, tree: &TreeId, target: &str) {
        let Some(trees) = self.trees.trees() else {
            return;
        };
        let Some(head) = self.head(tree) else {
            return;
        };
        if let Some((kind, pack)) = self.extra_pack(target) {
            let mut looked_extra = self
                .looked_extra
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            let key = (tree.clone(), kind.clone());
            if looked_extra.get(&key) == Some(&head) {
                return;
            }
            let started = std::time::Instant::now();
            let result = trees.ensure_extra_cloud_pack(
                tree,
                &self.url,
                kind,
                &pack.dirs,
                &pack.repack_paths,
                Some(target),
                &trees::fetch_from_mirror,
            );
            if !matches!(
                result,
                Ok(trees::PackOutcome::Skipped(_) | trees::PackOutcome::NoRoom(_))
            ) {
                report(
                    tree,
                    &result,
                    started,
                    &format!("unpacked {kind} from"),
                    true,
                );
            }
            if !matches!(
                result,
                Ok(trees::PackOutcome::InUse(_) | trees::PackOutcome::NotUseful(_))
            ) && crate::steps::current().is_none_or(|activity| !activity.cancelled())
            {
                looked_extra.insert(key, head);
            }
            return;
        }
        let mut looked = self.looked.lock().unwrap_or_else(PoisonError::into_inner);
        if looked.get(tree) == Some(&head) {
            return;
        }
        let started = std::time::Instant::now();
        let at = |commits: &Mutex<HashMap<TreeId, Commit>>| {
            let commits = commits.lock().unwrap_or_else(PoisonError::into_inner);
            commits.get(tree).cloned()
        };
        let passed = at(&self.passed);
        let next = trees::NextBuild {
            paths: &self.paths,
            built: &|| at(&self.built),
            passed: passed.as_ref(),
            target: Some(target),
        };
        let result = trees.refresh_cloud_pack(tree, &self.url, &next, &trees::fetch_from_mirror);
        // A pack the mirror holds but this tree cannot take says nothing new on every build.
        if !matches!(
            result,
            Ok(trees::PackOutcome::Skipped(_) | trees::PackOutcome::NoRoom(_))
        ) {
            report(tree, &result, started, "now builds from", true);
        }
        if matches!(result, Ok(trees::PackOutcome::Unpacked { .. })) {
            self.built
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .remove(tree);
        }
        // While another command uses the tree, its next build looks again. So does a build into
        // another directory after a pack that brought nothing for this one.
        if matches!(
            result,
            Ok(trees::PackOutcome::InUse(_) | trees::PackOutcome::NotUseful(_))
        ) {
            put(&self.passed, tree, head);
        } else if crate::steps::current().is_none_or(|activity| !activity.cancelled()) {
            looked.insert(tree.clone(), head);
        }
    }
}

impl crate::build::CompileStep for Repack {
    fn before(&self, tree: &TreeId, target: &str) {
        self.before_build(tree, target);
    }

    fn built(&self, tree: &TreeId, target: &str) {
        let Some(head) = self.head(tree) else {
            return;
        };
        // A build of one pack's directories says nothing about what the others hold.
        if let Some((kind, _)) = self.extra_pack(target) {
            if let Some(trees) = self.trees.trees() {
                trees.note_pack_build(tree, kind, head);
            }
        } else {
            put(&self.built, tree, head);
        }
    }
}

/// Sends the bundle in `file`, which holds `saved` in `commits` commits changing `files`, and
/// says what it saved.
/// A failure keeps the ticket held and the tree as it is (the release stops at the save), so
/// the work stays in the container, and its message says what to do next.
fn send(
    hub: &CloudHub,
    file: &Path,
    saved: ignite_git::save::Saved,
    commits: u32,
    files: Vec<String>,
) -> Result<Saved> {
    let bytes = std::fs::read(file).map_err(|e| Error::Io(format!("{}: {e}", file.display())))?;
    let ticket = hub.ticket_id();
    let kept = format!(
        "{ticket} is still held, and its work is still in this tree (commit {})",
        saved.commit
    );
    match hub.send_bundle(&bytes) {
        Ok(stored) => Ok(Saved {
            branch: stored.saved,
            commits,
            uncommitted: saved.uncommitted,
            files,
        }),
        Err(BundleFailure::NotSaved(reason)) => Err(Error::Invalid(format!(
            "the hub did not save the work of {ticket}: {reason}. {kept}."
        ))),
        // Never read as a failed push: the hub may have pushed before the answer was lost.
        Err(BundleFailure::Unconfirmed(reason)) => Err(Error::Unreachable(format!(
            "the hub did not confirm that it saved the work of {ticket}, and may have pushed it \
             to {branch} anyway: {reason}. {kept}. Before you run the release again, check \
             whether {branch} on the remote holds commit {commit} (`git ls-remote <remote> \
             {branch}`).",
            branch = saved.branch,
            commit = saved.commit,
        ))),
    }
}

/// [`LandTrees`] of a cloud session: a landing gates in the checkout, which is the ticket tree,
/// and leaves the saved-work ref for the hub to delete.
///
/// A container has no landing tree, but a landing still needs one for a moment: to run the
/// `[land] recheck_on_overlap` checks on a replay onto a tip that moved, and to rerun a failing
/// check at the tip to see whether staging already fails it. On 2026-12-03 a cloud worker's
/// finished, checked ticket was refused four times with "no landing tree is free" for that
/// reason, and on a busy staging every cloud landing would be. So the checkout itself is lent:
/// a clean checkout is detached at the commit asked for, and given back on its branch's
/// current tip when the landing releases it. Those uses run one at a time, after the gate.
pub struct CloudLandTrees {
    pub inner: MachineTrees,
    /// The checkout while it is lent as a landing tree.
    pub lent: std::sync::Mutex<Option<Lent>>,
    /// Publishes the commit of a protected landing. Without it, no landing here is protected.
    pub publisher: Option<Publisher>,
}

/// The checkout lent as a landing tree, and the branch to put it back on.
#[derive(Clone, Debug)]
pub struct Lent {
    pub tree: TreeId,
    pub path: std::path::PathBuf,
    pub branch: String,
    owner: Option<Handle>,
}

impl CloudLandTrees {
    #[must_use]
    pub fn new(inner: MachineTrees) -> Self {
        Self {
            inner,
            lent: std::sync::Mutex::new(None),
            publisher: None,
        }
    }

    /// The same trees, whose landings are protected through `hub`. `scratch` holds each bundle
    /// while it is sent.
    #[must_use]
    pub fn publishing(self, hub: Arc<CloudHub>, staging: &str, scratch: PathBuf) -> Self {
        let remote = &self.inner.trees.config().remote;
        let base = ignite_core::refname::tracking_ref(remote, staging);
        Self {
            publisher: Some(Publisher { hub, base, scratch }),
            ..self
        }
    }

    fn lent(&self) -> std::sync::MutexGuard<'_, Option<Lent>> {
        self.lent
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Keep the checkout exclusive through the last hub reply. Every way out of the
    /// nightly loop, including a failed claim or completion, gives the branch back.
    pub(crate) fn with_nightly<T>(
        &self,
        tree: &TreeId,
        ticket: &TicketId,
        run: impl FnOnce(&mut NightlyCheckout<'_>) -> Result<T>,
    ) -> Result<T> {
        let lent = self.lent();
        if lent.is_some() {
            return Err(Error::Invalid("the checkout is in use".into()));
        }
        let held = self
            .ticket_tree(tree)?
            .filter(|lease| lease.ticket == *ticket && lease.branch.is_some())
            .ok_or_else(|| {
                Error::Invalid("the nightly ticket does not hold this checkout".into())
            })?;
        let current_branch = self.branch(&held.path)?;
        if !self.uncommitted(&held.path)?.is_empty() {
            return Err(Error::Invalid(
                "nightly work requires a clean ticket branch".into(),
            ));
        }
        let (tip, detached) = if current_branch == held.branch {
            (self.head(&held.path)?, None)
        } else if current_branch.is_none() {
            // A prior exploration continuation left this clean checkout detached at its pin
            // so the next continuation does not switch back to the ticket branch and rewrite
            // source files that Cargo would then recompile.
            let branch = held.branch.as_deref().expect("checked nightly branch");
            let name = format!("refs/heads/{branch}");
            let tip = ignite_git::refs::local_ref(&held.path, &name)?
                .ok_or_else(|| Error::NotFound(format!("branch {branch} of {}", held.tree)))?;
            (tip, Some(self.head(&held.path)?))
        } else {
            return Err(Error::Invalid(
                "nightly work requires a clean ticket branch".into(),
            ));
        };
        let mut checkout = NightlyCheckout {
            trees: self,
            tip,
            held,
            detached,
            keep_pin: false,
        };
        let result = run(&mut checkout);
        if result.is_err() || !checkout.keep_pin {
            checkout.restore()?;
        }
        result
    }

    /// Detaches the clean, leased checkout at `at` and returns it as a landing tree; `None` when
    /// the checkout has edits, no lease or no branch, since lending it would lose them, and when
    /// it already holds `at` on its branch. A landing's gate asks for a landing tree at the
    /// rebased commit, which the checkout holds, so the gate keeps running in the ticket tree
    /// and only the rechecks at other commits borrow it.
    fn lend(&self, at: &Commit, owner: Option<&Handle>) -> Result<Option<TreeLease>> {
        let mut lent = self.lent();
        if let Some(held) = lent.as_ref() {
            if held.owner.as_ref() != owner {
                return Ok(None);
            }
            if self.inner.head(&held.path)? != *at {
                ignite_git::worktree::checkout_detached(&held.path, at)?;
            }
            return Ok(Some(held.lease(at)));
        }
        let status = self.inner.trees.status()?;
        let Some(row) = status
            .trees
            .into_iter()
            .find(|row| row.kind == trees::Kind::Ticket && row.state == "leased")
        else {
            return Ok(None);
        };
        let Some(branch) = self.inner.branch(&row.path)? else {
            return Ok(None);
        };
        if self.inner.head(&row.path)? == *at || !self.inner.uncommitted(&row.path)?.is_empty() {
            return Ok(None);
        }
        ignite_git::worktree::checkout_detached(&row.path, at)?;
        let held = Lent {
            tree: row.tree,
            path: row.path,
            branch,
            owner: owner.cloned(),
        };
        let lease = held.lease(at);
        *lent = Some(held);
        Ok(Some(lease))
    }

    /// Puts the checkout back on its branch at the branch's current tip.
    fn restore(&self, owner: Option<&Handle>, tree: Option<&TreeId>) -> Result<()> {
        let mut lent = self.lent();
        let Some(held) = lent.as_ref().filter(|held| {
            held.owner.as_ref() == owner && tree.is_none_or(|tree| tree == &held.tree)
        }) else {
            return Ok(());
        };
        let name = format!("refs/heads/{}", held.branch);
        let tip = ignite_git::refs::local_ref(&held.path, &name)?
            .ok_or_else(|| Error::NotFound(format!("branch {} of {}", held.branch, held.tree)))?;
        ignite_git::worktree::check_out_keeping(&held.path, &held.branch, &tip)?;
        *lent = None;
        Ok(())
    }
}

/// A nightly command borrows one ticket tree. Checking the branch out between
/// exploration batches or 75-minute continuations at the same commit rewrites sources
/// and makes Cargo rebuild them on the next continuation.
pub(crate) struct NightlyCheckout<'a> {
    trees: &'a CloudLandTrees,
    held: TicketTree,
    tip: Commit,
    detached: Option<Commit>,
    keep_pin: bool,
}

impl NightlyCheckout<'_> {
    pub(crate) fn ticket(&self) -> &TicketId {
        &self.held.ticket
    }

    /// Leaves the clean exploration pin checked out when `with_nightly` returns so a
    /// continuation at the same commit does not bounce through the ticket branch.
    pub(crate) fn keep_pin(&mut self) {
        self.keep_pin = true;
    }

    fn check(&self) -> Result<()> {
        let path = &self.held.path;
        let branch = if self.detached.is_some() {
            None
        } else {
            self.held.branch.as_ref()
        };
        if self.trees.ticket_tree(&self.held.tree)?.as_ref() != Some(&self.held)
            || self.trees.branch(path)?.as_ref() != branch
            || self.trees.head(path)? != *self.detached.as_ref().unwrap_or(&self.tip)
            || !self.trees.uncommitted(path)?.is_empty()
        {
            return Err(Error::Invalid(
                "the audit checkout changed during execution".into(),
            ));
        }
        Ok(())
    }

    fn restore(&mut self) -> Result<()> {
        if self.detached.is_some() {
            self.check()?;
            let branch = self.held.branch.as_deref().expect("checked nightly branch");
            ignite_git::worktree::switch_back(&self.held.path, branch)?;
            self.detached = None;
        }
        Ok(())
    }

    /// Matrix jobs have independent pins. Only exploration can keep a pin for
    /// the next assignment, and every assignment checks its lease and files anew.
    /// Moving directly from one detached pin to another avoids bouncing through
    /// the ticket branch and rewriting files unchanged between the two pins.
    pub(crate) fn on_master<T>(
        &mut self,
        at: &Commit,
        exploration: bool,
        run: impl FnOnce(&TreeId, &Path) -> Result<T>,
    ) -> Result<T> {
        self.check()?;
        if at == &self.tip {
            self.restore()?;
        } else if self.detached.as_ref() != Some(at) {
            ignite_git::worktree::checkout_detached_keeping(&self.held.path, at)?;
            self.detached = Some(at.clone());
            self.check()?;
        }
        let result = run(&self.held.tree, &self.held.path);
        self.check()?;
        if !exploration {
            self.restore()?;
        }
        result
    }
}

impl Lent {
    fn lease(&self, at: &Commit) -> TreeLease {
        TreeLease {
            tree: self.tree.clone(),
            path: self.path.clone(),
            branch: self.branch.clone(),
            at: at.clone(),
        }
    }
}

impl crate::host::LandingTrees for CloudLandTrees {
    fn lease(
        &self,
        _holder: &str,
        owner: &Handle,
        at: &Commit,
        _keep_free: usize,
    ) -> Result<Option<TreeLease>> {
        self.lend(at, Some(owner))
    }

    fn release(&self, owner: &Handle, tree: &TreeId, _built: Option<&Commit>) -> Result<()> {
        self.restore(Some(owner), Some(tree))
    }

    fn abandon(&self, owner: &Handle) -> Result<()> {
        self.restore(Some(owner), None)
    }
}

impl LandTrees for CloudLandTrees {
    fn lease_stamp(&self, _tree: &TreeId) -> Result<String> {
        Err(Error::Invalid(
            "Cloud cannot stack a second ticket in its only checkout".to_owned(),
        ))
    }
    fn continuation(&self, tree: &TreeId) -> Result<crate::trees::continuation::Lease> {
        self.inner.continuation(tree)
    }
    fn transfer(
        &self,
        _from: &TicketId,
        _stack: &crate::trees::continuation::Stack,
        _bundle: bool,
    ) -> Result<()> {
        Err(ignite_core::traits::Error::Invalid(
            "This machine cannot continue an in-tree stack".into(),
        ))
    }
    fn end_stack(
        &self,
        _stack: &crate::trees::continuation::Stack,
        _ticket: &TicketId,
        _branch: &str,
    ) -> Result<()> {
        Err(Error::Invalid("This machine has no in-tree stack".into()))
    }
    fn save_stack(
        &self,
        _stack: &crate::trees::continuation::Stack,
        _path: &Path,
    ) -> Result<Vec<String>> {
        Err(Error::Invalid("This machine has no in-tree stack".into()))
    }

    fn ticket_tree(&self, tree: &TreeId) -> Result<Option<TicketTree>> {
        self.inner.ticket_tree(tree)
    }

    fn branch(&self, path: &Path) -> Result<Option<String>> {
        self.inner.branch(path)
    }

    fn head(&self, path: &Path) -> Result<Commit> {
        self.inner.head(path)
    }

    fn uncommitted(&self, path: &Path) -> Result<Vec<String>> {
        self.inner.uncommitted(path)
    }

    fn commits(&self, path: &Path, from: &Commit, to: &Commit) -> Result<Vec<Commit>> {
        self.inner.commits(path, from, to)
    }

    fn subjects(&self, path: &Path, from: &Commit, to: &Commit) -> Result<Vec<String>> {
        self.inner.subjects(path, from, to)
    }

    fn is_ancestor(&self, path: &Path, ancestor: &Commit, descendant: &Commit) -> Result<bool> {
        self.inner.is_ancestor(path, ancestor, descendant)
    }

    fn seed_for_gate(
        &self,
        tree: &TreeId,
        built: &Commit,
        at: &Commit,
        outputs: &[String],
    ) -> Option<String> {
        self.inner.seed_for_gate(tree, built, at, outputs)
    }

    /// There is no landing tree, so every pass gates in the ticket tree, and a landing that
    /// needs a second tree for a moment borrows the checkout (see [`CloudLandTrees`]).
    fn lease_landing_keeping(
        &self,
        _holder: &str,
        at: &Commit,
        _keep_free: usize,
    ) -> Result<Option<GateTree>> {
        self.lend(at, None).map(|lease| {
            lease.map(|lease| GateTree {
                tree: lease.tree,
                path: lease.path,
            })
        })
    }

    fn lease_landing_for_products(
        &self,
        holder: &str,
        at: &Commit,
        _products: &[String],
    ) -> Result<Option<GateTree>> {
        self.lease_landing_keeping(holder, at, 0)
    }

    fn lends_only_tree(&self) -> bool {
        true
    }

    fn release_landing(&self, tree: &TreeId, _built_at: Option<&Commit>) -> Result<()> {
        self.restore(None, Some(tree))
    }

    fn release_ticket(&self, tree: &TreeId, _park_at: &Commit, _caller: Option<u32>) -> Result<()> {
        self.inner.trees.free_checkout(tree)
    }

    fn delete_saved(&self, _ticket: &TicketId) -> Result<()> {
        Ok(())
    }

    fn publish_protected(&self, path: &Path, ticket: &TicketId, commit: &Commit) -> Result<()> {
        let publisher = self.publisher.as_ref().ok_or_else(unpublished)?;
        publisher.publish(path, ticket, commit)
    }

    /// The hub deletes the ref when it hears that the landing ended.
    fn withdraw_protected(&self, _ticket: &TicketId) -> Result<()> {
        Ok(())
    }
}

#[cfg(test)]
#[path = "cloud_trees_tests.rs"]
mod tests;
