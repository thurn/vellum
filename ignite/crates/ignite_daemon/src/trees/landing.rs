//! Landing trees: they stay at the tip, and a landing or a tip verification leases one so that
//! it builds only what one change added.

use std::collections::HashMap;
use std::fs::File;
use std::path::{Path, PathBuf};

use ignite_core::ids::{Commit, Handle, TicketId, TreeId};
use ignite_core::time::Timestamp;
use ignite_core::traits::{Error, Result};
use ignite_git::{changed, worktree};
use ignite_store::local::{builds, handle_stops, handles as handle_store, trees as store};
use rusqlite::Connection;

use super::{Kind, Locked, TreeLease, Trees, choice, head, park_branch, store_error};

/// How long a replay waiter keeps its claim without polling again before the allocator considers
/// it gone. Replays poll every 15 seconds, so four intervals cover transient daemon pauses
/// without letting a wedged caller block verification indefinitely.
pub(crate) const LANDING_WAITER_TTL_S: f64 = 60.0;

/// A live replay waiting for the next free landing tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct LandingWaiter {
    holder: String,
    owner: Option<Handle>,
    last_seen: Timestamp,
}

/// Whether the verb that leased a landing tree under the handle `owner` will still use it: its
/// handle is `running` in the local database, and, for a verb that runs in a verb process (see
/// `server/process.rs`), the process still holds `verbs/<handle>/lock` in the Ignite home or the
/// daemon runs the verb again once it finds the process dead. At start that is a verb process
/// that outlived the previous daemon, or a verb the previous daemon ran (or whose process died)
/// that this one runs again under the same handle (see `server/resume.rs`); while the daemon
/// runs, a verb that has not finished.
///
/// This is the only place that decides it. A handle the restarted daemon finds running but
/// cannot run again is ended `incomplete` just after start; its tree is freed by the next
/// landing lease ([`Trees::lease_landing`]).
///
/// A verb process that still holds its lock is alive whatever its handle's row says: a daemon
/// that took a hung process for dead and ended its handle must not give its trees to the next
/// verb while the process, and the commands it runs, still work in them.
pub fn owner_alive(db: &Connection, owner: &str) -> bool {
    owner_alive_in(db, owner, &crate::update::Home::from_env().root)
}

/// [`owner_alive`], with the verb processes' locks in the Ignite home `home`.
pub fn owner_alive_in(db: &Connection, owner: &str, home: &Path) -> bool {
    let handle = Handle::new(owner).ok();
    if handle
        .as_ref()
        .is_some_and(|handle| crate::verbproc::alive(home, handle))
    {
        return true;
    }
    let Ok(Some(row)) = handle_store::get(db, owner) else {
        return false;
    };
    if row.state != "running" {
        return false;
    }
    // A verb run by the daemon itself names no process.
    row.pid.is_none() || crate::server::RUN_AGAIN_AFTER_DEATH.contains(&row.verb.as_str())
}

impl Trees {
    /// Leases a free landing tree at `tip` to a holder without a handle, such as tip
    /// verification, the one built nearest the tip; `None` when all are busy.
    pub fn lease_landing(&self, holder: &str, tip: &Commit) -> Result<Option<TreeLease>> {
        self.lease_landing_keeping(holder, None, tip, 0)
    }

    /// Leases a landing tree at `tip` to the verb with the handle `owner`, such as a landing,
    /// and records the handle with the lease. A verb run again after a restart gets back the
    /// tree its handle held, untouched when it is already at `tip` (the commands still running
    /// in it are taken over, see `crate::adopt`) and reset to `tip` otherwise. Any other verb
    /// gets the free tree built nearest the tip; `None` when all are busy.
    pub fn lease_landing_for(
        &self,
        holder: &str,
        owner: &Handle,
        tip: &Commit,
    ) -> Result<Option<TreeLease>> {
        self.lease_landing_keeping(holder, Some(owner), tip, 0)
    }

    /// Leases a free landing tree at `tip` to idle work, but only while another landing tree
    /// stays free, so that a landing or tip verification that arrives while the idle work runs
    /// still finds one. Idle work can hold a tree for a long build, and nothing stops it for
    /// a tree. `None` when fewer than two landing trees are free.
    pub fn lease_spare_landing(&self, holder: &str, tip: &Commit) -> Result<Option<TreeLease>> {
        self.lease_landing_keeping(holder, None, tip, 1)
    }

    /// Leases a landing tree at `tip` as [`Trees::lease_landing_keeping`] does, while more than
    /// `keep_free` trees are free, but among free trees prefers the one that built the most of
    /// `products`, nearest the tip, falling back to the tree built nearest the tip.
    ///
    /// A tip round runs several families of checks at once, each in its own landing tree. Given
    /// whichever tree was built nearest the tip, a family that needs the `client` build often got
    /// a tree that had never built it: a tip-class `client` build took 11.9 minutes there,
    /// against 2.2 minutes in a tree that had built it a few commits earlier.
    pub fn lease_landing_for_products(
        &self,
        holder: &str,
        owner: Option<&Handle>,
        tip: &Commit,
        products: &[String],
        keep_free: usize,
    ) -> Result<Option<TreeLease>> {
        self.lease_landing_preferring(holder, owner, tip, keep_free, products, false)
    }

    /// Leases a landing tree at `tip` for a waiting replay, preferring `products` nearest `tip`.
    /// When every landing tree is busy, records `(holder, owner)` as a live waiting replay so
    /// fresh background work yields the next released tree.
    pub fn lease_landing_for_replay(
        &self,
        holder: &str,
        owner: Option<&Handle>,
        tip: &Commit,
        products: &[String],
    ) -> Result<Option<TreeLease>> {
        self.lease_landing_preferring(holder, owner, tip, 0, products, true)
    }

    /// Withdraws a pending replay wait for `(holder, owner)` on stop, timeout or cancellation.
    pub fn cancel_landing_wait(&self, holder: &str, owner: Option<&Handle>) {
        let mut locked = self.lock();
        Self::remove_landing_waiter(&mut locked, holder, owner);
    }

    /// Whether a live replay waits for a landing tree, so that a sweep holding one gives it up
    /// (see [`crate::tip`]).
    pub fn replay_waits(&self) -> bool {
        let mut locked = self.lock();
        self.prune_landing_waiters(&mut locked);
        !locked.landing_waiters.is_empty()
    }

    /// Clears all pending replay waits owned by `owner`, such as when its verb finishes or dies.
    pub fn clear_landing_waiters_for_owner(&self, owner: &Handle) {
        let mut locked = self.lock();
        locked
            .landing_waiters
            .retain(|waiter| waiter.owner.as_ref() != Some(owner));
    }

    /// The landing trees that are currently busy and who holds them, for diagnostics when a
    /// waiting replay gives up. A tree that no lease holds is named with the process that keeps
    /// it from being leased.
    pub fn landing_holders(&self) -> Result<Vec<String>> {
        let locked = self.lock();
        let root = self.root_in(&locked.db);
        let rows = store::all(&locked.db).map_err(|e| store_error(&e))?;
        let mut holders = Vec::new();
        for row in rows
            .iter()
            .filter(|row| row.kind == Kind::Landing.as_str() && self.inner.config.uses(&root, row))
        {
            if row.state != store::State::Free.as_str() {
                let who = match (row.ticket.as_deref(), row.owner.as_deref()) {
                    (Some(holder), Some(owner)) => format!("{holder} ({owner})"),
                    (Some(holder), None) => holder.to_owned(),
                    (None, Some(owner)) => format!("{} ({owner})", row.state),
                    (None, None) => row.state.clone(),
                };
                holders.push(format!("{}: {who}", row.id));
                continue;
            }
            let id = super::disk::id_of(row)?;
            let path = Path::new(&row.path);
            if Self::has_build_slot(&locked, &id) {
                holders.push(format!("{}: active build", row.id));
            } else if super::Seeding::involves(path) {
                holders.push(format!("{}: seeding", row.id));
            } else if Self::legacy_command_in(&locked, path) {
                holders.push(format!("{}: active command", row.id));
            } else if let Some(blocked) = self.blocked_by(&id, path)? {
                holders.push(format!("{}: {blocked}", row.id));
            }
        }
        holders.sort();
        Ok(holders)
    }

    /// How many commits apart a build at `built` and `tip` are, counting the commits each has
    /// that the other lacks; `None` when the tree was never built or a commit is unknown.
    ///
    /// Only the commits `tip` had that `built` lacked were counted before. A tree built at a
    /// commit newer than `tip` then counted as no distance away, as near as one built at `tip`
    /// itself, though going back recompiles everything the newer commits changed. Culprit
    /// searches and historical attribution lease trees at older commits: on 2026-12-09, five
    /// searches over one range on one machine probed the same commits again in trees up to 48
    /// commits ahead, 600 to 740 CPU-seconds for each probe.
    fn apart(&self, built: Option<&str>, tip: &Commit) -> Option<usize> {
        let built = Commit::new(built?).ok()?;
        ignite_git::refs::commits_apart(&self.inner.config.repo, &built, tip).ok()
    }

    /// Leases the landing tree `owner` already holds, or else the free landing tree built
    /// nearest `tip` if more than `keep_free` are free.
    pub(crate) fn lease_landing_keeping(
        &self,
        holder: &str,
        owner: Option<&Handle>,
        tip: &Commit,
        keep_free: usize,
    ) -> Result<Option<TreeLease>> {
        self.lease_landing_preferring(holder, owner, tip, keep_free, &[], false)
    }

    /// [`Trees::lease_landing_keeping`], preferring among free trees the one that holds the most
    /// of `products` (see [`Trees::lease_landing_for_products`]).
    fn lease_landing_preferring(
        &self,
        holder: &str,
        owner: Option<&Handle>,
        tip: &Commit,
        keep_free: usize,
        products: &[String],
        priority: bool,
    ) -> Result<Option<TreeLease>> {
        let kept = {
            let mut locked = self.lock();
            self.free_dead_owners(&locked)?;
            self.prune_landing_waiters(&mut locked);
            let kept = match owner {
                Some(owner) => Self::owned(&locked, owner, holder)?,
                None => None,
            };
            if kept.is_some() && priority {
                Self::remove_landing_waiter(&mut locked, holder, owner);
            }
            kept
        };
        let held = kept.is_some();
        let (tree, _reset_guard) = match kept {
            Some(tree) => (tree, None),
            None => {
                match self.take_free_landing(holder, owner, tip, keep_free, products, priority)? {
                    Some((tree, guard)) => (tree, Some(guard)),
                    None => match self
                        .take_from_idle(holder, owner, tip, keep_free, products, priority)?
                    {
                        Some((tree, guard)) => (tree, Some(guard)),
                        None => return Ok(None),
                    },
                }
            }
        };
        let path = PathBuf::from(self.row(&tree)?.path);
        let branch = park_branch(&tree);
        if held && head::commit_at(&path).as_ref() == Some(tip) {
            return Ok(Some(TreeLease {
                tree,
                path,
                branch,
                at: tip.clone(),
            }));
        }
        if let Err(error) = worktree::reset(&path, &branch, tip, &self.inner.config.keep.get()) {
            let _ = store::release(&self.lock().db, tree.as_str(), None, &self.now());
            return Err(error);
        }
        Ok(Some(TreeLease {
            tree,
            path,
            branch,
            at: tip.clone(),
        }))
    }

    /// Whether a landing that changes `change` builds less at `head` in its ticket tree
    /// `ticket`, whose build matches `built`, than in any free landing tree.
    ///
    /// A landing whose branch was rebased over other commits gated in a landing tree, which
    /// stays near the tip, so that it builds only what the change adds. On 2026-11-19 a
    /// one-card comment change, rebased over commits that touched only another Cargo
    /// workspace, rebuilt 74 crates downstream of the card's crate in a landing tree, while its
    /// ticket tree, where `ignite check` had just built that change, had nothing to rebuild.
    ///
    /// Each tree is measured as [`choice`] measures one for a ticket: first the build
    /// directories the change's files want that the tree lacks, then the files that differ
    /// between the commit its build matches and `head` and that lie in a directory holding one
    /// of those build directories (a commit to another workspace rebuilds nothing the gate
    /// needs). A tie goes to the landing tree, which then moves nearer the tip.
    pub fn ticket_builds_less(
        &self,
        ticket: &TreeId,
        built: &Commit,
        head: &Commit,
        change: &[String],
    ) -> Result<bool> {
        let keep = self.inner.config.keep.get();
        let wanted = choice::wanted(&keep, change);
        let roots: Vec<&str> = wanted
            .iter()
            .map(|dir| dir.rsplit_once('/').map_or("", |(parent, _)| parent))
            .collect();
        let cost = |path: &Path, base: Option<&str>| {
            let changed = base
                .and_then(|base| Commit::new(base).ok())
                .and_then(|base| changed::between(&self.inner.config.repo, &base, head).ok())
                .map_or(usize::MAX, |files| {
                    files
                        .iter()
                        .filter(|file| roots.iter().any(|root| choice::within(file, root)))
                        .count()
                });
            (choice::missing(path, &wanted), changed)
        };
        let (root, rows) = {
            let locked = self.lock();
            (
                self.root_in(&locked.db),
                store::all(&locked.db).map_err(|e| store_error(&e))?,
            )
        };
        let best = rows
            .iter()
            .filter(|row| {
                row.kind == Kind::Landing.as_str()
                    && row.state == store::State::Free.as_str()
                    && self.inner.config.uses(&root, row)
            })
            .map(|row| cost(Path::new(&row.path), row.built_commit.as_deref()))
            .min();
        let own = cost(Path::new(&self.row(ticket)?.path), Some(built.as_str()));
        Ok(best.is_some_and(|best| own < best))
    }

    /// The commit `tree`'s builds match, for a landing gating its ticket: the commit of its
    /// most recent held build, else the commit the tree row records (see
    /// [`Trees::record_build`]); `None` when neither is known.
    ///
    /// The row's commit moves only when a lease prebuilds a tree or a landing frees one, so for
    /// a ticket tree it stays at the commit the ticket started from while its checks build the
    /// change. Each held build records the commit its tree had checked out (see
    /// `crate::build::store`), which is the nearest record of what the tree last built.
    pub fn ticket_built(&self, tree: &TreeId) -> Result<Option<Commit>> {
        let locked = self.lock();
        let held = builds::all(&locked.db).map_err(|e| store_error(&e))?;
        let newest = held
            .iter()
            .filter(|build| build.tree == tree.as_str() && build.outcome == builds::HELD)
            .filter_map(|build| {
                let at = ignite_core::time::Timestamp::parse(&build.updated_at).ok()?;
                Some((at, build.built_commit.as_deref()?))
            })
            .max_by_key(|(at, _)| *at)
            .map(|(_, commit)| commit.to_owned());
        let recorded = match newest {
            Some(commit) => Some(commit),
            None => store::get(&locked.db, tree.as_str())
                .map_err(|e| store_error(&e))?
                .and_then(|row| row.built_commit),
        };
        Ok(recorded.and_then(|commit| Commit::new(commit).ok()))
    }

    /// The landing tree `owner` holds for `holder`, if any: one a previous daemon leased to the
    /// verb that this daemon runs again under the same handle, or one a verb process asks for
    /// again after a restart cut its call off. The holder must match as well, because one verb
    /// can hold several landing trees at once: a tip round runs several families at once, each
    /// in its own tree under its own holder, and matching on the owner alone gave the second
    /// family the first family's tree.
    fn owned(locked: &Locked, owner: &Handle, holder: &str) -> Result<Option<TreeId>> {
        let rows = store::all(&locked.db).map_err(|e| store_error(&e))?;
        rows.into_iter()
            .find(|row| {
                row.state == store::State::Landing.as_str()
                    && row.owner.as_deref() == Some(owner.as_str())
                    && row.ticket.as_deref() == Some(holder)
            })
            .map(|row| TreeId::new(row.id).map_err(|e| Error::Invalid(e.to_string())))
            .transpose()
    }

    fn waiter_alive(&self, locked: &Locked, waiter: &LandingWaiter, now: Timestamp) -> bool {
        if now.seconds_since(waiter.last_seen) > LANDING_WAITER_TTL_S {
            return false;
        }
        let Some(owner) = &waiter.owner else {
            return true;
        };
        if self
            .inner
            .steps
            .by_handle(owner)
            .is_some_and(|activity| activity.stop_requested())
        {
            return false;
        }
        if handle_stops::get(&locked.db, owner.as_str())
            .ok()
            .flatten()
            .is_some_and(|stop| stop.asked)
        {
            return false;
        }
        let Ok(Some(row)) = handle_store::get(&locked.db, owner.as_str()) else {
            return false;
        };
        if row.state != "running" {
            return false;
        }
        if row.pid.is_some()
            && !crate::verbproc::alive(&crate::update::Home::from_env().root, owner)
        {
            return false;
        }
        true
    }

    fn prune_landing_waiters(&self, locked: &mut Locked) {
        let now = self.inner.clock.now();
        let waiters = std::mem::take(&mut locked.landing_waiters);
        locked.landing_waiters = waiters
            .into_iter()
            .filter(|waiter| self.waiter_alive(locked, waiter, now))
            .collect();
    }

    fn note_landing_waiter(&self, locked: &mut Locked, holder: &str, owner: Option<&Handle>) {
        let now = self.inner.clock.now();
        if let Some(existing) = locked
            .landing_waiters
            .iter_mut()
            .find(|w| w.holder == holder && w.owner.as_ref() == owner)
        {
            existing.last_seen = now;
        } else {
            locked.landing_waiters.push(LandingWaiter {
                holder: holder.to_owned(),
                owner: owner.cloned(),
                last_seen: now,
            });
        }
    }

    fn remove_landing_waiter(locked: &mut Locked, holder: &str, owner: Option<&Handle>) {
        locked
            .landing_waiters
            .retain(|w| !(w.holder == holder && w.owner.as_ref() == owner));
    }

    /// Orders `free` landing trees by how many of `products` they hold, then how near those
    /// builds lie to `tip`, then how near the tree itself was built to `tip`.
    fn sort_free_landings(
        &self,
        locked: &Locked,
        free: &mut [&ignite_store::local::rows::Tree],
        tip: &Commit,
        products: &[String],
    ) -> Result<()> {
        let held = if products.is_empty() {
            Vec::new()
        } else {
            builds::all(&locked.db).map_err(|e| store_error(&e))?
        };
        let mut distances: HashMap<Option<String>, usize> = HashMap::new();
        let mut distance = |built: Option<&str>| {
            *distances
                .entry(built.map(str::to_owned))
                .or_insert_with(|| self.apart(built, tip).unwrap_or(usize::MAX))
        };
        free.sort_by_cached_key(|row| {
            let tree = distance(row.built_commit.as_deref());
            let mut missing = 0;
            let mut behind = 0usize;
            for product in products {
                // A tree keeps one row per package set a product was built for, each at the
                // commit it was built at, so the nearest of them says how much the tree has.
                // A row recorded before builds kept their commit counts as built when the
                // tree last built.
                let nearest = held
                    .iter()
                    .filter(|build| {
                        build.tree == row.id
                            && build.product == *product
                            && build.outcome == builds::HELD
                    })
                    .map(|build| {
                        distance(
                            build
                                .built_commit
                                .as_deref()
                                .or(row.built_commit.as_deref()),
                        )
                    })
                    .min();
                match nearest {
                    Some(apart) => behind = behind.saturating_add(apart),
                    None => missing += 1,
                }
            }
            (missing, behind, tree)
        });
        Ok(())
    }

    /// Picks the free landing tree that holds the most of `products`, then the one whose builds
    /// of them lie nearest `tip`, then the one built nearest `tip`, if more than `keep_free` are
    /// free, and marks it landing for `holder` and `owner`.
    fn take_free_landing(
        &self,
        holder: &str,
        owner: Option<&Handle>,
        tip: &Commit,
        keep_free: usize,
        products: &[String],
        priority: bool,
    ) -> Result<Option<(TreeId, File)>> {
        let mut locked = self.lock();
        self.prune_landing_waiters(&mut locked);
        let effective_keep = if priority {
            keep_free
        } else {
            keep_free.max(locked.landing_waiters.len())
        };
        let rows = store::all(&locked.db).map_err(|e| store_error(&e))?;
        let root = self.root_in(&locked.db);
        let mut free: Vec<_> = rows
            .iter()
            .filter(|row| {
                row.kind == Kind::Landing.as_str()
                    && row.state == store::State::Free.as_str()
                    && self.inner.config.uses(&root, row)
            })
            .collect();
        if free.len() <= effective_keep {
            if priority {
                self.note_landing_waiter(&mut locked, holder, owner);
            }
            return Ok(None);
        }
        self.sort_free_landings(&locked, &mut free, tip, products)?;
        let idle_can_take_slot =
            !super::slots::idle_needs_ordinary_slot(Some(holder), owner.is_some())
                || self.idle_can_take_slot(&locked, &rows);
        let mut ready = 0;
        let mut chosen = None;
        for row in free {
            if let Some(guard) = self.landing_reset_guard(&locked, row)? {
                ready += 1;
                if idle_can_take_slot || !self.occupied(&locked, row) {
                    chosen.get_or_insert((row, guard));
                }
                if chosen.is_some() && ready > effective_keep {
                    break;
                }
            }
        }
        let Some((row, guard)) = chosen.filter(|_| ready > effective_keep) else {
            if priority {
                self.note_landing_waiter(&mut locked, holder, owner);
            }
            return Ok(None);
        };
        let now = self.now();
        let leased = store::lease(
            &locked.db,
            &row.id,
            store::State::Landing,
            Some(holder),
            None,
            None,
            &now,
        )
        .map_err(|e| store_error(&e))?;
        if !leased {
            if priority {
                self.note_landing_waiter(&mut locked, holder, owner);
            }
            return Ok(None);
        }
        if let Some(owner) = owner {
            store::set_owner(&locked.db, &row.id, owner.as_str()).map_err(|e| store_error(&e))?;
        }
        Self::remove_landing_waiter(&mut locked, holder, owner);
        Ok(Some((super::disk::id_of(row)?, guard)))
    }

    /// A landing or tip round that finds no free tree can stop a funded audit or a
    /// reserved native sweep. Wait at most [`crate::stop::STOP_WAIT`] for its verb
    /// to free the tree and exit. Retry normal admission so a command that outlived
    /// the verb still protects its checkout from a reset.
    ///
    /// A native sweep past its repair deadline ([`crate::idle::REPAIR_HOLDER`]) may also
    /// stop one, though it leaves `keep_free` trees free. On cygnus, with two landing
    /// trees, an idle audit held one, so the day-overdue sweep found no spare tree, took
    /// the last one as stoppable work, and lost it to the next landing. It stops the audit
    /// only when the audit's tree would leave more than `keep_free` trees free.
    ///
    /// Such a sweep that finds no spare tree asks again for the last one under
    /// [`crate::idle::OVERDUE_HOLDER`], and may stop an audit for it: an overdue check comes
    /// before idle work, while a landing or tip round can still stop the sweep in turn.
    fn take_from_idle(
        &self,
        holder: &str,
        owner: Option<&Handle>,
        tip: &Commit,
        keep_free: usize,
        products: &[String],
        priority: bool,
    ) -> Result<Option<(TreeId, File)>> {
        let stops = keep_free == 0 || holder == crate::idle::REPAIR_HOLDER;
        if !stops || crate::idle::is_idle_holder(Some(holder)) {
            return Ok(None);
        }
        let (rows, root, effective_keep) = {
            let mut locked = self.lock();
            self.prune_landing_waiters(&mut locked);
            let effective_keep = if priority {
                keep_free
            } else {
                keep_free.max(locked.landing_waiters.len())
            };
            let rows = store::all(&locked.db).map_err(|e| store_error(&e))?;
            (rows, self.root_in(&locked.db), effective_keep)
        };
        let free = rows
            .iter()
            .filter(|row| {
                row.kind == Kind::Landing.as_str()
                    && row.state == store::State::Free.as_str()
                    && self.inner.config.uses(&root, row)
            })
            .count();
        if free < effective_keep {
            return Ok(None);
        }
        let local = rows.iter().filter(|row| self.inner.config.uses(&root, row));
        let Some(activity) = self.stop_audit_for(holder, local) else {
            return Ok(None);
        };
        let since = std::time::Instant::now();
        let wait = self.inner.stop_wait;
        if activity.wait_finished(wait) {
            self.process_exited(&activity, wait.saturating_sub(since.elapsed()));
        }
        self.free_dead_owners(&self.lock())?;
        self.take_free_landing(holder, owner, tip, keep_free, products, priority)
    }

    /// Ask one audit, or an overdue sweep on the last tree, to give back its tree or build
    /// slot. A native sweep stops only an audit, never another sweep's lease. The caller must
    /// release the tree lock before waiting for the job to finish.
    pub(super) fn stop_audit_for<'a>(
        &self,
        holder: &str,
        rows: impl Iterator<Item = &'a ignite_store::local::rows::Tree>,
    ) -> Option<std::sync::Arc<crate::steps::Activity>> {
        let sweep = matches!(
            holder,
            crate::idle::REPAIR_HOLDER | crate::idle::OVERDUE_HOLDER
        );
        rows.filter(|row| {
            let victim = row.ticket.as_deref();
            row.kind == Kind::Landing.as_str()
                && row.state == store::State::Landing.as_str()
                && if sweep {
                    victim == Some(crate::idle::AUDIT_HOLDER)
                } else {
                    crate::idle::is_stoppable_holder(victim)
                }
        })
        .find_map(|row| {
            let job = Handle::new(row.owner.clone()?).ok()?;
            let activity = self.inner.steps.by_handle(&job)?;
            if !activity.stop_requested() {
                activity.request_stop().ok()?;
                eprintln!("ignite: stopping idle job {job} in {} for {holder}", row.id);
            }
            Some(activity)
        })
    }

    /// A verb stopped while waiting for cleanup can release its lease even while
    /// another process still uses the tree. Keep the next checkout reset behind
    /// the same protections as build output cleanup. A process that nothing owns any more is
    /// ended instead (see [`super::leftovers`]), or the tree would never be leased again.
    fn landing_reset_guard(
        &self,
        locked: &Locked,
        row: &ignite_store::local::rows::Tree,
    ) -> Result<Option<File>> {
        let path = Path::new(&row.path);
        let id = super::disk::id_of(row)?;
        if Self::has_build_slot(locked, &id)
            || super::Seeding::involves(path)
            || Self::legacy_command_in(locked, path)
        {
            return Ok(None);
        }
        let guard = super::slots::try_exclusive(path)?;
        if guard.is_some() && self.clear_leftovers(locked, &id, path)? {
            Ok(guard)
        } else {
            Ok(None)
        }
    }

    /// Frees every landing tree whose owner finished without freeing it, such as a verb that a
    /// restarted daemon kept a tree for but then ended `incomplete`, or one run again that
    /// finished without asking for a landing tree. The next lease resets the tree.
    pub(super) fn free_dead_owners(&self, locked: &Locked) -> Result<()> {
        let rows = store::all(&locked.db).map_err(|e| store_error(&e))?;
        for row in rows {
            let Some(owner) = row.owner.as_deref() else {
                continue;
            };
            if row.state == store::State::Landing.as_str() && !owner_alive(&locked.db, owner) {
                let _guard = if crate::idle::is_idle_holder(row.ticket.as_deref()) {
                    let Some(guard) = self.landing_reset_guard(locked, &row)? else {
                        continue;
                    };
                    Some(guard)
                } else {
                    // Commands its owner left may still run there; end them before the next reset.
                    let ended = Self::end_processes(Path::new(&row.path), None)?;
                    if !ended.is_empty() {
                        eprintln!(
                            "ignite: ended {} process(es) {owner} left in {}",
                            ended.len(),
                            row.id
                        );
                    }
                    None
                };
                eprintln!(
                    "ignite: freeing landing tree {}: {owner} finished without freeing it",
                    row.id
                );
                store::release(&locked.db, &row.id, None, &self.now())
                    .map_err(|e| store_error(&e))?;
            }
        }
        Ok(())
    }

    /// Names the ticket a leased ticket tree holds, keeping its branch: the hub numbers an ad
    /// hoc ticket only when it files it, after the tree was leased under a placeholder.
    pub fn set_ticket(&self, tree: &TreeId, ticket: &TicketId) -> Result<()> {
        store::set_ticket(&self.lock().db, tree.as_str(), ticket.as_str())
            .map_err(|e| store_error(&e))?;
        Ok(())
    }

    /// Frees a landing tree; `built_at` is the commit its builds now match, if it built.
    pub fn release_landing(&self, tree: &TreeId, built_at: Option<&Commit>) -> Result<()> {
        let row = self.row(tree)?;
        if row.state != store::State::Landing.as_str() {
            return Err(Error::Conflict(format!(
                "tree {tree} is {}, not landing",
                row.state
            )));
        }
        store::release(
            &self.lock().db,
            tree.as_str(),
            built_at.map(Commit::as_str),
            &self.now(),
        )
        .map_err(|e| store_error(&e))?;
        Ok(())
    }
}
