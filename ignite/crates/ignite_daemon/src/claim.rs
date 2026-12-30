//! Starting and releasing tickets.
//!
//! - `ignite start <ticket> [--reservation <code>]` leases a build tree at the tip, claims the
//!   ticket at the hub for the asking session and that tree, and prints the brief: the ticket,
//!   its tree, the title to set, the files it names and what each dependency left behind.
//!   `ignite start "<summary>"` files an `adhoc` ticket and claims it in the same request.
//! - `ignite brief` prints the brief again.
//! - `ignite release -m "<note>" [--needs <what>]` saves what the tree holds on the remote
//!   (`repository.saved` and the ticket's ID), gives the ticket back with the note and frees the tree. If the save's push
//!   fails, the release fails and the session keeps the ticket.
//! - `ignite close -m "<reason>"` closes a ticket that needs no landing and frees the tree.
//!
//! [`ClaimHook`], a hook the server runs after every request from a leased tree, renews the
//! ticket's lease and prints the comments and edits that others made to the ticket since the
//! session's previous command (see `watch`). Each held ticket keeps a silence clock, when its
//! session last ran a command, saved across restarts (see `activity`). The daemon's stall
//! procedure (see `dispatchd_stall`) reads it through [`Claims::quiet_since`] when the server has
//! no record of the session's last command, and releases a stopped session's ticket through
//! [`Claims::release_session`].
//!
//! The hub's hand-off routes and the build trees are reached through [`TicketDesk`] and
//! [`TreeDesk`], so this module is tested against fakes of them.

mod activity;
pub(crate) mod base;
pub(crate) mod brief;
mod close_guard;
mod finish;
pub use finish::{CloseVerb, HeldInfo, ReleaseVerb};
pub(crate) mod off_checks;
mod parse;
mod unstack;
mod watch;

#[cfg(test)]
pub(crate) mod fakes;
#[cfg(test)]
mod off_checks_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod train_tests;
#[cfg(test)]
mod unlanded_tests;
#[cfg(test)]
mod unstack_tests;
#[cfg(test)]
mod watch_tests;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use rusqlite::Connection;

use ignite_core::admission::{self, COMPILES_FROM_CORES, Worked};
use ignite_core::ids::{Commit, Handle, MachineId, Seq, SessionId, TicketId, TreeId};
use ignite_core::protocol::client::{Exit, Reply, Request};
use ignite_core::protocol::hub::{ReleaseCause, TicketBrief};
use ignite_core::protocol::tickets::TicketDetail;
use ignite_core::time::Timestamp;
use ignite_core::traits::{Clock, Error, Result};
use ignite_git::unique::Unique;
use ignite_store::local::{rows, shown, trees as tree_rows};

use crate::server::{Context, Verb};

pub use base::staging_tip;
pub use watch::ClaimHook;

use parse::{checkout_failure, failure, parse_start};

/// The `--needs` value that sets a ticket aside for a person, which requires a note.
pub const NEEDS_PERSON: &str = "person";

/// What `ignite start` asks the hub to claim.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// A ticket by ID, with the code of the reservation made for this session, if any.
    Ticket { id: TicketId, code: Option<String> },
    /// A summary from which the hub files an `adhoc` ticket.
    Adhoc(String),
}

/// `POST /claims`: claim a ticket for one session and tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimRequest {
    pub target: Target,
    pub machine: MachineId,
    pub session: SessionId,
    pub tree: TreeId,
}

/// What a release saved: the branch on the remote, its commit count beyond the integration
/// branch (including any snapshot of uncommitted work), and the paths in that snapshot.
/// An empty branch means nothing was saved: `ignite pool stop --discard` gave the tree back.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Saved {
    pub branch: String,
    pub commits: u32,
    pub uncommitted: Vec<String>,
    /// Every path the saved branch changes since it forked from the integration branch. The hub
    /// keeps them so that dispatch can refuse the cloud a ticket whose saved work touches a
    /// path matching `[pool.cloud] refuse_paths`, even when its text names none.
    pub files: Vec<String>,
}

/// `POST /release`: the ticket goes back to the queue with a note, the saved branch and, with
/// `needs`, the label `needs:<needs>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseRequest {
    pub ticket: TicketId,
    pub machine: MachineId,
    pub session: SessionId,
    pub note: String,
    pub needs: Option<String>,
    pub saved: Saved,
    /// Why the ticket is given back, which decides whether the hub counts the release.
    pub cause: ReleaseCause,
    pub recovery: Option<ignite_core::protocol::hub::ClaimRecovery>,
    /// `--hold-until`: how long the hub keeps the ticket from the pool.
    pub hold: Option<ignite_core::protocol::hub::ReleaseHold>,
    /// `ignite close` refused this session because of the ticket's revert mark.
    pub restoration_refused: bool,
    /// The calibration a cloud container does not match (`CloudRelease::incompatible`).
    pub incompatible: Option<String>,
}

/// The hub's hand-off routes as this module needs them.
pub trait TicketDesk: Send + Sync {
    /// `GET /tickets/<id>?comments=1&history=1`.
    fn detail(&self, ticket: &TicketId) -> Result<TicketDetail>;
    /// The machine's landed tickets, the history behind expected cores.
    fn history(&self, machine: &MachineId) -> Result<Vec<Worked>>;
    /// Claims the target. A reserved ticket needs its reservation's code; a lapsed or wrong
    /// code, or a ticket that another session holds, is [`Error::Conflict`].
    fn claim(&self, claim: &ClaimRequest) -> Result<TicketBrief>;
    /// The brief of a ticket the session already holds.
    fn brief(&self, ticket: &TicketId, session: &SessionId) -> Result<TicketBrief>;
    fn release(&self, release: &ReleaseRequest) -> Result<()>;
    /// Closes the ticket without a landing and frees its worker.
    fn close(
        &self,
        ticket: &TicketId,
        machine: &MachineId,
        session: &SessionId,
        reason: &str,
        allow_off: bool,
        replaced_by: Option<&Commit>,
    ) -> Result<()>;
}

/// A branch of saved work that a lease checked out: how many commits it holds beyond the tip,
/// who made them, and whether the last is unfinished work saved at release.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resumed {
    pub commits: u32,
    pub authors: Vec<String>,
    pub last_saved: bool,
}

/// A ticket tree leased to one ticket, on `branch`, based at the tip `at`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leased {
    pub tree: TreeId,
    pub path: PathBuf,
    pub branch: String,
    pub at: Commit,
    /// The ticket's saved branch, when an earlier release left one and the lease checked it out.
    pub resumed: Option<Resumed>,
}

/// The answer to a lease.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lease {
    Leased(Leased),
    /// Every ticket tree is leased; the handle finishes when one is free.
    Waiting(Handle),
}

/// The build trees as this module needs them.
pub trait TreeDesk: Send + Sync {
    /// Leases a free ticket tree to the ticket and session at `tip`, checking out the ticket's
    /// saved branch if the remote has one. With `compiles`, the tree that holds the build
    /// directories beside `files` (the files the ticket names) and is built nearest the tip is
    /// chosen and its usual builds start at once. A lease that waits records `start`, the
    /// request of the `ignite start` that asked, with its handle, so that a daemon that restarts
    /// meanwhile runs that `start` again under the handle instead of ending it.
    fn lease(
        &self,
        ticket: &TicketId,
        session: &SessionId,
        tip: &Commit,
        build: BuildChoice,
        start: &Request,
    ) -> Result<Lease>;
    /// The newest commit that the tree's `HEAD` and `tip` share. It is older than `tip` when
    /// the tree holds saved work that was never rebased onto it.
    fn base(&self, tree: &TreeId, tip: &Commit) -> Result<Commit>;
    /// Commits whatever the tree holds as one commit marked as saved at release and pushes it
    /// as the ticket's saved work (`repository.saved`). A failed push is an error and leaves the tree as it was.
    fn save(&self, tree: &TreeId, ticket: &TicketId) -> Result<Saved>;
    /// Saves both tickets' branches of the stack in its tree, as [`TreeDesk::save`] does for
    /// one, for a release from a stack whose parent failed.
    fn save_stack(
        &self,
        stack: &crate::trees::continuation::Stack,
    ) -> Result<Vec<(TicketId, Saved)>> {
        let _ = stack;
        Err(ignite_core::traits::Error::Invalid(
            "This machine has no in-tree stack".into(),
        ))
    }
    /// Saves only while the claim is still recoverable and the remote ref has not moved.
    fn save_for_recovery(
        &self,
        tree: &TreeId,
        ticket: &TicketId,
        session: &SessionId,
        still_orphaned: &dyn Fn() -> Result<bool>,
    ) -> Result<Option<Saved>>;
    /// Ends the tree's processes, resets it to a clean checkout and frees it. `caller` is the
    /// `ignite` client asking, whose process is spared so that it can print the reply.
    fn reset(&self, tree: &TreeId, caller: Option<u32>) -> Result<()>;
    /// Deletes the ticket's saved branch, once the ticket is closed.
    fn drop_saved(&self, ticket: &TicketId) -> Result<()>;
    /// The uncommitted paths a close would discard.
    fn uncommitted(&self, tree: &TreeId) -> Result<Vec<String>>;
    /// Commits on HEAD or the leased branch that the integration branch and any verified audit
    /// history lack, oldest first, each as its short hash and subject.
    fn unlanded(
        &self,
        tree: &TreeId,
        branch: &str,
        promoted: Option<&Commit>,
    ) -> Result<Vec<String>>;
    /// What HEAD and the leased branch would still add to `tip`, compared by content.
    fn unique_work(&self, tree: &TreeId, branch: &str, tip: &Commit) -> Result<Unique>;

    /// Names the ticket a leased tree holds, keeping its branch.
    fn set_ticket(&self, tree: &TreeId, ticket: &TicketId) -> Result<()>;
}

/// Whether a session may claim at all. After releasing a worker's ticket, the daemon
/// refuses claims from that worker until it hands them another ticket (see `dispatchd_wake`).
pub trait StartGate: Send + Sync {
    /// The refusal's text when `session` may not start `ticket` (`None` for a summary).
    fn refuse_start(&self, session: &SessionId, ticket: Option<&TicketId>) -> Option<String>;
}

/// Whether a session has an `ignite` command running, `ignite wait` included.
pub trait RunningCommands: Send + Sync {
    fn running(&self, session: &SessionId) -> bool;
}

impl RunningCommands for crate::server::Server {
    fn running(&self, session: &SessionId) -> bool {
        self.current_command(session)
            .is_some_and(|command| command.ended_at.is_none())
    }
}

/// One ticket held on this machine.
#[derive(Clone, Debug)]
struct Held {
    ticket: TicketId,
    session: SessionId,
    tree: TreeId,
    path: PathBuf,
    branch: String,
    /// The commit the tree was leased at; unknown after a restart.
    at: Option<Commit>,
    /// How that commit was chosen; `None` after a restart.
    base: Option<base::How>,
    /// The brief as last fetched; `None` after a restart or an edit to the ticket.
    brief: Option<TicketBrief>,
    /// When the last command ended, or when a running one was last seen.
    active_at: Timestamp,
    /// Whether this daemon has read the ticket's comments and history since it started.
    synced: bool,
}

#[derive(Default)]
struct State {
    held: BTreeMap<TreeId, Held>,
    /// The change feed's position, once known.
    cursor: Option<Seq>,
    /// Held tickets the feed says changed since their session's last command.
    dirty: BTreeSet<TicketId>,
    /// Trees whose reset failed after their ticket was given up. Nobody holds them, so
    /// [`Claims::tick`] keeps retrying the reset until it works.
    reset_failed: BTreeSet<TreeId>,
    /// Trees whose ticket `ignite close` refused to close because of its revert mark, until the
    /// tree is freed (see [`Claims::close_was_refused`]).
    close_refused: BTreeSet<TreeId>,
    /// The silence clock rows last written, so that only a change is written again.
    saved: BTreeMap<TreeId, rows::ClaimActivity>,
}

/// The tickets held on this machine, shared by verbs, request hooks, and headless dispatch.
pub struct Claims {
    clock: Arc<dyn Clock>,
    desk: Arc<dyn TicketDesk>,
    trees: Arc<dyn TreeDesk>,
    /// The server, once it exists: it is built with verbs that hold these claims.
    commands: OnceLock<Arc<dyn RunningCommands>>,
    /// The gate that may refuse a start once headless dispatch is initialized (see [`StartGate`]).
    gate: OnceLock<Arc<dyn StartGate>>,
    db: Mutex<Connection>,
    state: Mutex<State>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Claims {
    /// Reads the leased ticket trees and their silence clocks from the local database, so a
    /// restarted daemon still knows which tickets it holds and how long each session has been
    /// quiet.
    pub fn new(
        clock: Arc<dyn Clock>,
        desk: Arc<dyn TicketDesk>,
        trees: Arc<dyn TreeDesk>,
        db: Connection,
    ) -> Result<Arc<Claims>> {
        let now = clock.now();
        let mut state = State::default();
        let rows = tree_rows::all(&db).map_err(|e| Error::Io(e.to_string()))?;
        for row in rows {
            if let Some(held) = held_from_row(&row, now) {
                state.held.insert(held.tree.clone(), held);
            }
        }
        for row in activity::recorded(&db) {
            let held = TreeId::new(row.tree.clone())
                .ok()
                .and_then(|tree| state.held.get_mut(&tree))
                .filter(|held| held.ticket.as_str() == row.ticket);
            match held {
                Some(held) => {
                    activity::restore(held, &row);
                    state.saved.insert(held.tree.clone(), row);
                }
                // The tree was freed or leased to another ticket while no daemon ran.
                None => {
                    let _ = ignite_store::local::activity::clear(&db, &row.tree);
                }
            }
        }
        Ok(Arc::new(Claims {
            clock,
            desk,
            trees,
            commands: OnceLock::new(),
            gate: OnceLock::new(),
            db: Mutex::new(db),
            state: Mutex::new(state),
        }))
    }

    /// Tells the silence clock which sessions have a command running. Until this is called, none
    /// counts as running. A second call changes nothing.
    pub fn watch_commands(&self, commands: Arc<dyn RunningCommands>) {
        let _ = self.commands.set(commands);
    }

    /// Gives `ignite start` the gate that may refuse it. A second call changes nothing.
    pub fn gate_starts(&self, gate: Arc<dyn StartGate>) {
        let _ = self.gate.set(gate);
    }

    /// When `session`, which holds a ticket tree, last ran a command or was last seen running
    /// one. The clock is saved, so after a restart it still counts from before the restart.
    pub fn quiet_since(&self, session: &SessionId) -> Option<Timestamp> {
        let state = lock(&self.state);
        state
            .held
            .values()
            .filter(|h| &h.session == session)
            .map(|h| h.active_at)
            .max()
    }

    /// The tree a working directory is inside, with the ticket and session holding it.
    pub fn holder(&self, cwd: &Path) -> Option<(TreeId, TicketId, SessionId)> {
        self.forget_released();
        let state = lock(&self.state);
        held_at(&state, cwd).map(|h| (h.tree.clone(), h.ticket.clone(), h.session.clone()))
    }

    /// Gives back `session`'s ticket on behalf of headless dispatch and saves its work on a branch:
    /// the note is `reason` followed by what was saved.
    pub fn release_session(
        &self,
        ctx: &Context,
        session: &SessionId,
        ticket: &TicketId,
        reason: &str,
        cause: ReleaseCause,
    ) -> Result<()> {
        self.release_session_if(ctx, session, ticket, reason, cause, &|| true)
            .map(|_| ())
    }

    /// Checks `should_release` again after saving the work, just before returning the lease.
    pub(crate) fn release_session_if(
        &self,
        ctx: &Context,
        session: &SessionId,
        ticket: &TicketId,
        reason: &str,
        cause: ReleaseCause,
        should_release: &dyn Fn() -> bool,
    ) -> Result<bool> {
        self.release_session_as(ctx, session, ticket, reason, (cause, None), should_release)
    }

    pub(super) fn release_session_as(
        &self,
        ctx: &Context,
        session: &SessionId,
        ticket: &TicketId,
        reason: &str,
        (cause, incompatible): (ReleaseCause, Option<String>),
        should_release: &dyn Fn() -> bool,
    ) -> Result<bool> {
        if !should_release() {
            return Ok(false);
        }
        let held = {
            let state = lock(&self.state);
            let found = state
                .held
                .values()
                .find(|h| &h.session == session && &h.ticket == ticket);
            found.cloned()
        }
        .ok_or_else(|| Error::NotFound(format!("{session} holds no tree for {ticket}")))?;
        let note = |saved: &Saved| finish::release_note(reason, saved);
        let given = self
            .prepare_release(ctx, &held, note, None, cause)
            .map(|release| ReleaseRequest {
                incompatible,
                ..release
            });
        if !should_release() {
            return Ok(false);
        }
        match given.and_then(|release| self.give_back(&held, release, None)) {
            // The ticket is released either way. A tree whose reset failed keeps the ticket's
            // branch until the retry, and the next lease of the ticket frees it (see `trees`).
            Ok(given) => {
                if let Some(error) = given.reset {
                    eprintln!(
                        "ignite: released {ticket}, but {} not reset: {error}",
                        held.tree
                    );
                }
                Ok(true)
            }
            // A tree that a waiting `ignite start "<summary>"` was given keeps the ad hoc
            // placeholder name until the session runs `start` again and claims it. When the
            // daemon restarts in between, nothing claims it: the hub has never heard of the
            // name and answers every release with "Unknown ticket", so the tree stayed leased
            // and the daemon reminded the session every 15 minutes, for hours. There is
            // nothing to release at the hub, and `give_back` saved the work before asking, so
            // the tree is freed here.
            Err(Error::NotFound(_)) if is_placeholder(ticket) => {
                if let Some(error) = self.free(&held, None) {
                    eprintln!("ignite: {} not reset: {error}", held.tree);
                }
                Ok(true)
            }
            Err(error) => Err(error),
        }
    }

    fn start(&self, ctx: &Context, req: &Request) -> Reply {
        let (target, session) = match parse_start(req) {
            Ok(parsed) => parsed,
            Err(reply) => return reply,
        };
        let ticket = match &target {
            Target::Ticket { id, .. } => Some(id),
            Target::Adhoc(_) => None,
        };
        if let Some(refusal) = self
            .gate
            .get()
            .and_then(|g| g.refuse_start(&session, ticket))
        {
            return Reply::text(Exit::Conflict, refusal);
        }
        if let Target::Ticket { id, .. } = &target {
            self.claim_restored(ctx, &target, id, &session);
            if let Some(reply) = self.already_held(id, &session, &ctx.config.repository.staging) {
                return reply;
            }
        }
        let now = ctx.clock.now();
        let detail = match &target {
            Target::Ticket { id, .. } => match self.desk.detail(id) {
                Ok(detail) => Some(detail),
                Err(error) => return failure(&error, &format!("cannot read {id}")),
            },
            Target::Adhoc(_) => None,
        };
        let base = match base::choose(ctx, detail.as_ref()) {
            Ok(base) => base,
            Err(error) => {
                return checkout_failure(
                    ctx,
                    &error,
                    "cannot read the tip",
                    "reading the checkout base",
                );
            }
        };
        let tip = base.commit.clone();
        // Speculative builds can make a diagnosis wait for the resources it is investigating.
        // Let the session lease a tree and request build products when it needs them.
        let diagnosis = detail
            .as_ref()
            .is_some_and(|detail| brief::guide_for_labels(&detail.ticket) == Some("justiciar"));
        let compiles =
            !diagnosis && self.expected_cores(ctx, detail.as_ref(), now) >= COMPILES_FROM_CORES;
        let lease_id = match &target {
            Target::Ticket { id, .. } => id.clone(),
            // The hub numbers an ad hoc ticket only when it files it, and the tree's branch needs
            // a name before that.
            Target::Adhoc(_) => adhoc_branch_name(now),
        };
        let choice = BuildChoice::for_ticket(detail.as_ref(), compiles);
        let leased = match self.trees.lease(&lease_id, &session, &tip, choice, req) {
            Ok(Lease::Leased(leased)) => leased,
            Ok(Lease::Waiting(handle)) => return brief::waiting_for_tree(handle),
            Err(error) => {
                return checkout_failure(
                    ctx,
                    &error,
                    "cannot lease a tree",
                    "reading saved work for checkout",
                );
            }
        };
        let claim = ClaimRequest {
            target,
            machine: ctx.machine.clone(),
            session: session.clone(),
            tree: leased.tree.clone(),
        };
        let brief = match self.confirm_lease(&claim, &lease_id, detail.as_ref(), req.pid) {
            Ok(brief) => brief,
            Err(reply) => return *reply,
        };
        self.remember(&brief, &leased, &base.how, &session, detail.as_ref(), now);
        let tree = brief::TreeView {
            tree: &leased.tree,
            path: &leased.path,
            branch: &leased.branch,
            at: Some(&leased.at),
            base: self.trees.base(&leased.tree, &leased.at).ok(),
            resumed: leased.resumed.as_ref(),
            how: &base.how,
            cli: session.is_cli(),
        };
        Reply {
            exit: Exit::Success,
            text: brief::render(&brief, &tree),
            json: Some(brief::json(&brief, &tree)),
            handle: None,
        }
    }

    /// The reply for a ticket this machine already holds: the brief again for its own session,
    /// a lost claim for any other.
    ///
    /// A local hold that the hub no longer backs (the ticket was closed, or reopened or
    /// reassigned at the hub, without the holder running `ignite close` or `ignite release`) is
    /// not a hold: its tree's work is saved, the tree is freed and the start goes on. Without
    /// this, a regression the hub reopened stayed held by the tree of the session that had
    /// closed it, and every worker handed it was refused for 45 minutes.
    fn already_held(&self, id: &TicketId, session: &SessionId, staging: &str) -> Option<Reply> {
        self.forget_released();
        let held = {
            let state = lock(&self.state);
            state.held.values().find(|h| &h.ticket == id).cloned()?
        };
        if &held.session == session {
            return Some(self.brief_reply(&held, staging));
        }
        let refusal = |why: String| {
            Some(Reply::text(
                Exit::Conflict,
                format!(
                    "held     {id} is held by another session in {}{why}",
                    held.tree
                ),
            ))
        };
        match self.at_hub(id, &held.session) {
            finish::AtHub::Held | finish::AtHub::Away | finish::AtHub::Unknown => {
                refusal(String::new())
            }
            finish::AtHub::Closed | finish::AtHub::Lost => match self.free_saved(&held) {
                Ok(()) => None,
                Err(error) => refusal(format!(", which the hub no longer names, but {error}")),
            },
        }
    }

    fn expected_cores(&self, ctx: &Context, detail: Option<&TicketDetail>, now: Timestamp) -> f64 {
        let history = self.desk.history(&ctx.machine).unwrap_or_default();
        let (planner, files) = match detail {
            Some(detail) => (detail.ticket.cores, brief::named_files(&detail.ticket)),
            None => (None, Vec::new()),
        };
        let mut areas: Vec<String> = files.iter().map(|f| admission::area_of(f, &[])).collect();
        areas.sort();
        areas.dedup();
        admission::expected_cores(planner, &areas, &history, now)
    }

    /// Records the new claim, and marks every comment and history entry the ticket has as
    /// shown, because the brief carries the ticket as it is.
    fn remember(
        &self,
        brief: &TicketBrief,
        leased: &Leased,
        how: &base::How,
        session: &SessionId,
        detail: Option<&TicketDetail>,
        now: Timestamp,
    ) {
        let ticket = brief.ticket.id.clone();
        let marks = rows::Shown {
            tree: leased.tree.to_string(),
            ticket: ticket.to_string(),
            comment: detail.map_or(0, watch::newest_comment),
            history: detail.map_or(0, watch::newest_history),
        };
        // A failed write only means a later command may show an old change again.
        let _ = shown::set(&lock(&self.db), &marks);
        let mut state = lock(&self.state);
        if state.cursor.is_none() {
            state.cursor = Some(brief.ticket.version);
        }
        state.dirty.remove(&ticket);
        state.held.insert(
            leased.tree.clone(),
            Held {
                ticket,
                session: session.clone(),
                tree: leased.tree.clone(),
                path: leased.path.clone(),
                branch: leased.branch.clone(),
                at: Some(leased.at.clone()),
                base: Some(how.clone()),
                brief: Some(brief.clone()),
                active_at: now,
                synced: true,
            },
        );
        drop(state);
        self.save_activity([&leased.tree]);
    }

    /// The held ticket of the request's tree, or the reply that refuses the request.
    fn held_for(&self, req: &Request) -> std::result::Result<Held, Reply> {
        self.forget_released();
        let state = lock(&self.state);
        let Some(held) = held_at(&state, &req.cwd) else {
            return Err(Reply::text(
                Exit::Usage,
                format!(
                    "no ticket: {} is not inside a leased tree; run this from the tree that \
                     `ignite start` printed",
                    req.cwd.display()
                ),
            ));
        };
        if req.session.as_ref() != Some(&held.session) {
            return Err(Reply::text(
                Exit::Conflict,
                format!(
                    "lost     {} belongs to another session; do not use this path again",
                    held.tree
                ),
            ));
        }
        Ok(held.clone())
    }

    fn brief_reply(&self, held: &Held, staging: &str) -> Reply {
        let brief = match &held.brief {
            Some(brief) if brief.epic_design.is_none() && brief.repair_target.is_none() => {
                brief.clone()
            }
            // The common rules and selected sections can change without editing the child.
            _ => match self.desk.brief(&held.ticket, &held.session) {
                Ok(brief) => {
                    let mut state = lock(&self.state);
                    if let Some(h) = state.held.get_mut(&held.tree) {
                        h.brief = Some(brief.clone());
                    }
                    brief
                }
                Err(error) => return failure(&error, &format!("cannot read {}", held.ticket)),
            },
        };
        let how = held
            .base
            .clone()
            .unwrap_or_else(|| base::How::Branch(staging.to_owned()));
        let tree = brief::TreeView {
            tree: &held.tree,
            path: &held.path,
            branch: &held.branch,
            at: held.at.as_ref(),
            base: held
                .at
                .as_ref()
                .and_then(|at| self.trees.base(&held.tree, at).ok()),
            resumed: None,
            how: &how,
            cli: held.session.is_cli(),
        };
        Reply {
            exit: Exit::Success,
            text: brief::render(&brief, &tree),
            json: Some(brief::json(&brief, &tree)),
            handle: None,
        }
    }
}

/// A held ticket rebuilt from a leased tree's row.
fn held_from_row(row: &rows::Tree, now: Timestamp) -> Option<Held> {
    if row.kind != "ticket" || row.state != tree_rows::State::Leased.as_str() {
        return None;
    }
    Some(Held {
        ticket: TicketId::new(row.ticket.clone()?).ok()?,
        session: SessionId::new(row.session.clone()?).ok()?,
        tree: TreeId::new(row.id.clone()).ok()?,
        path: PathBuf::from(&row.path),
        branch: row
            .branch
            .as_deref()
            .unwrap_or_default()
            .trim_start_matches("bundle:")
            .trim_start_matches("train:")
            .trim_start_matches("stack:ready:")
            .to_owned(),
        at: None,
        base: None,
        brief: None,
        active_at: now,
        synced: false,
    })
}

fn held_at<'a>(state: &'a State, cwd: &Path) -> Option<&'a Held> {
    state.held.values().find(|h| cwd.starts_with(&h.path))
}

mod lease;
pub use lease::BuildChoice;
use lease::{adhoc_branch_name, is_placeholder};

/// `ignite start`: claims a ticket, leases a build tree at the tip and prints the ticket.
pub struct StartVerb(pub Arc<Claims>);

impl Verb for StartVerb {
    fn name(&self) -> &'static str {
        "start"
    }

    fn needs_the_tree_lease(&self) -> bool {
        false
    }

    fn run(&self, ctx: &Context, req: &Request) -> Reply {
        self.0.start(ctx, req)
    }
}

/// `ignite brief`: prints the ticket's brief again.
pub struct BriefVerb(pub Arc<Claims>);

impl Verb for BriefVerb {
    fn name(&self) -> &'static str {
        "brief"
    }

    fn run(&self, ctx: &Context, req: &Request) -> Reply {
        match self.0.held_for(req) {
            Ok(held) if held.branch.starts_with("stack:") => {
                lease::stack_brief(ctx, &held, &self.0)
            }
            Ok(held) => self.0.brief_reply(&held, &ctx.config.repository.staging),
            Err(reply) => reply,
        }
    }
}
