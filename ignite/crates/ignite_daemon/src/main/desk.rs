//! The adapters that join modules written against each other's traits: the hub's hand-off
//! routes as [`TicketDesk`], the machine's [`Trees`] as [`TreeDesk`], and the rest of the daemon
//! as the [`Host`] for headless dispatch.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};
use std::time::{Duration, Instant};

use ignite_core::admission::Worked;
use ignite_core::dispatch_pressure::{DispatchPressure, QueueRecovery};
use ignite_core::ids::{Commit, Handle, MachineId, SessionId, TicketId, TreeId};
use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::protocol::hub::{AdhocClaim, Claim, Close, Release, ReleaseCause, TicketBrief};
use ignite_core::protocol::tickets::TicketDetail;
use ignite_core::time::Timestamp;
use ignite_core::traits::{Error, Hub, Result};
use ignite_git::unique::{self, Unique};
use ignite_git::{changed, push, refs, save};

use crate::claim::{
    self, ClaimRequest, Claims, Leased, ReleaseRequest, Resumed, Saved, Target, TicketDesk,
    TreeDesk,
};
use crate::dispatchd::{Host, RunningVerb, SessionCommand, TICKET_ENDING_VERBS, ends_ticket};
use crate::handles::Handles;
use crate::hubclient::HubClient;
use crate::sched::Scheduler;
use crate::server::{Context, Server, error_reply};
use crate::supervise::RunLimit;
use crate::trees::{self, Kind, LeaseRequest, TreeLease, Trees};

#[cfg(test)]
mod lease_tests;

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// How long a waiting `ignite start` may go without any client waiting on its handle before the
/// daemon stops waiting for a tree on its behalf.
const WAITER_ABANDONED_AFTER: Duration = Duration::from_mins(10);
/// How often a waiting lease checks for a served tree and for a client that went away.
const WAITER_POLL: Duration = Duration::from_secs(30);
/// How long a tree held for a waiting `ignite start` waits for the client's next try before it
/// goes back to the free trees.
const SERVED_HELD_FOR: Duration = Duration::from_mins(5);

/// Whether a waiting lease's client has been away for too long to come back: nobody has waited
/// on its handle for `away`.
fn abandoned(away: Duration) -> bool {
    away >= WAITER_ABANDONED_AFTER
}

/// Trees held for a waiting `ignite start`'s next try, by the ticket and session that asked.
type Served = Arc<Mutex<BTreeMap<(TicketId, SessionId), TreeLease>>>;

/// [`TicketDesk`] over the hub's ticket and hand-off routes.
pub struct HubDesk {
    pub hub: Arc<HubClient>,
    pub machine: MachineId,
}

impl TicketDesk for HubDesk {
    fn detail(&self, ticket: &TicketId) -> Result<TicketDetail> {
        self.hub.ticket(ticket)
    }

    /// Without a machine history route, use the planner's core estimate.
    fn history(&self, _machine: &MachineId) -> Result<Vec<Worked>> {
        Ok(Vec::new())
    }

    fn claim(&self, claim: &ClaimRequest) -> Result<TicketBrief> {
        match &claim.target {
            Target::Ticket { id, code } => self.hub.claim(&Claim {
                ticket: id.clone(),
                machine: claim.machine.clone(),
                session: claim.session.clone(),
                tree: claim.tree.clone(),
                code: code.clone(),
            }),
            Target::Adhoc(summary) => self.hub.claim_adhoc(&AdhocClaim {
                summary: summary.clone(),
                machine: claim.machine.clone(),
                session: claim.session.clone(),
                tree: claim.tree.clone(),
            }),
        }
    }

    /// Claiming a ticket again from the session that holds it changes nothing at the hub and
    /// answers with its brief.
    fn brief(&self, ticket: &TicketId, session: &SessionId) -> Result<TicketBrief> {
        let detail = self.hub.ticket(ticket)?;
        let tree = detail
            .ticket
            .tree
            .ok_or_else(|| Error::NotFound(format!("{ticket} is held in no tree")))?;
        self.hub.claim(&Claim {
            ticket: ticket.clone(),
            machine: self.machine.clone(),
            session: session.clone(),
            tree,
            code: None,
        })
    }

    fn release(&self, release: &ReleaseRequest) -> Result<()> {
        let branch = Some(release.saved.branch.clone()).filter(|branch| !branch.is_empty());
        let request = Release {
            ticket: release.ticket.clone(),
            machine: release.machine.clone(),
            session: release.session.clone(),
            reason: release.note.clone(),
            needs: release.needs.clone(),
            files: release.saved.files.clone(),
            saved_commits: branch.as_ref().map(|_| release.saved.commits),
            branch,
            cause: release.cause,
            recovery: release.recovery.clone(),
            hold: release.hold.clone(),
            restoration_refused: release.restoration_refused,
            incompatible: release.incompatible.clone(),
        };
        if request.recovery.is_some() {
            // An older hub does not have this route, so it cannot ignore the lease guard.
            self.hub.recover_release(&request)
        } else {
            self.hub.release(&request)
        }
    }

    fn close(
        &self,
        ticket: &TicketId,
        machine: &MachineId,
        session: &SessionId,
        reason: &str,
        allow_off: bool,
        replaced_by: Option<&Commit>,
    ) -> Result<()> {
        self.hub.close(&Close {
            ticket: ticket.clone(),
            machine: machine.clone(),
            session: session.clone(),
            reason: reason.to_owned(),
            allow_off,
            replaced_by: replaced_by.cloned(),
        })
    }
}

/// [`TreeDesk`] over the machine's [`Trees`] and the remote.
pub struct TreeDeskOver {
    pub trees: Trees,
    pub staging: String,
    /// Set once the server exists: a lease that waits for a tree finishes through a handle.
    pub handles: OnceLock<Arc<Handles>>,
    /// Trees that came free for a waiting `ignite start`, kept for its next try.
    pub served: Served,
}

impl TreeDeskOver {
    pub fn new(trees: Trees, staging: &str) -> TreeDeskOver {
        TreeDeskOver {
            trees,
            staging: staging.to_owned(),
            handles: OnceLock::new(),
            served: Arc::default(),
        }
    }

    fn repo(&self) -> &Path {
        &self.trees.config().repo
    }

    fn remote(&self) -> &str {
        &self.trees.config().remote
    }

    fn path(&self, tree: &ignite_core::ids::TreeId) -> PathBuf {
        self.trees
            .path(tree)
            .unwrap_or_else(|| self.trees.root().join(tree.as_str()))
    }

    /// The ticket's saved branch on the remote, if it has one.
    fn saved_head(&self, ticket: &TicketId) -> Result<Option<Commit>> {
        let branch = self.trees.config().save_branch(ticket);
        match refs::remote_tip(self.repo(), self.remote(), &branch) {
            Ok(commit) => Ok(Some(commit)),
            Err(Error::NotFound(_)) => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn work_base(&self, tree: &TreeId) -> Result<String> {
        Ok(match self.trees.continuation(tree)?.repair {
            Some(target) => target.pin.head.to_string(),
            None => ignite_core::refname::tracking_ref(self.remote(), &self.staging),
        })
    }

    fn saved(&self, path: &Path, saved: save::Saved, tree: &TreeId) -> Result<Saved> {
        let base = self.work_base(tree)?;
        let range = format!("{base}..{}", saved.commit);
        let count = git(path, &["rev-list", "--count", &range])?;
        let commits = count
            .trim()
            .parse()
            .map_err(|error| Error::Io(format!("invalid saved commit count: {error}")))?;
        // The work is already pushed. A failed diff can only lose the file list.
        let files = changed::since_fork(path, &base, &saved.commit).unwrap_or_default();
        Ok(Saved {
            branch: saved.branch,
            commits,
            uncommitted: saved.uncommitted,
            files,
        })
    }

    fn resumed(&self, tip: &Commit, saved: &Commit) -> Result<Resumed> {
        // A dependency can name a base this machine has not fetched yet.
        refs::fetch_commit(self.repo(), self.remote(), tip)?;
        let range = format!("{tip}..{saved}");
        let authors = git(self.repo(), &["log", "--format=%an", &range])?;
        let mut authors: Vec<String> = authors.lines().map(str::to_owned).collect();
        let commits = authors.len() as u32;
        authors.sort();
        authors.dedup();
        let last = git(self.repo(), &["log", "-1", "--format=%B", saved.as_str()])?;
        Ok(Resumed {
            commits,
            authors,
            last_saved: last.contains(trees::SAVED_TRAILER),
        })
    }

    fn leased(lease: TreeLease, tip: &Commit, resumed: Option<Resumed>) -> Leased {
        Leased {
            tree: lease.tree,
            path: lease.path,
            branch: lease.branch,
            at: tip.clone(),
            resumed,
        }
    }
}

impl TreeDesk for TreeDeskOver {
    fn set_ticket(&self, tree: &TreeId, ticket: &TicketId) -> Result<()> {
        self.trees.set_ticket(tree, ticket)
    }

    fn base(&self, tree: &TreeId, tip: &Commit) -> Result<Commit> {
        let path = self.path(tree);
        refs::merge_base(&path, &refs::head(&path)?, tip)
    }

    fn lease(
        &self,
        ticket: &TicketId,
        session: &SessionId,
        tip: &Commit,
        build: claim::BuildChoice,
        start: &ignite_core::protocol::client::Request,
    ) -> Result<claim::Lease> {
        let saved = self.saved_head(ticket)?;
        // Read the saved history before taking a lease so a Git error cannot strand it.
        let resumed = saved
            .as_ref()
            .map(|saved| self.resumed(tip, saved))
            .transpose()?;
        let key = (ticket.clone(), session.clone());
        if let Some(lease) = lock(&self.served).remove(&key) {
            return Ok(claim::Lease::Leased(Self::leased(lease, tip, resumed)));
        }
        let request = LeaseRequest {
            ticket: ticket.clone(),
            session: Some(session.clone()),
            branch: ticket.to_string(),
            at: saved.clone().unwrap_or_else(|| tip.clone()),
            tip: tip.clone(),
            compiles: build.compiles,
            files: build.files,
            families: build.families,
            warm: build.warm,
            verifies_staging: build.verifies_staging,
        };
        let waiter = match self.trees.lease(request)? {
            trees::Lease::Ready(lease) => {
                return Ok(claim::Lease::Leased(Self::leased(lease, tip, resumed)));
            }
            trees::Lease::Waiting(waiter) => waiter,
        };
        let handles = self
            .handles
            .get()
            .ok_or_else(|| Error::Invalid("the daemon is still starting".to_owned()))?
            .clone();
        // The handle records the request: a daemon that restarts while the lease waits runs the
        // `start` again under it (`start` is resumable), and that run finds the tree if one was
        // leased to the session meanwhile.
        let handle = handles.create_for("start", Some(session), None, Some(start));
        let (served, finished, trees) = (self.served.clone(), handle.clone(), self.trees.clone());
        let waiting_session = session.clone();
        std::thread::spawn(move || {
            let mut last_seen = Instant::now();
            let reply = loop {
                match waiter.wait(WAITER_POLL) {
                    None => {
                        if handles.waits_of(&waiting_session) > 0 {
                            last_seen = Instant::now();
                        } else if abandoned(last_seen.elapsed()) {
                            // Dropping the waiter takes it off the queue, so a later release
                            // is not spent on a client that has gone.
                            break Reply::text(
                                Exit::Conflict,
                                format!(
                                    "gave up  nobody waited for a tree for {}; run `ignite start \
                                     {}` again",
                                    key.0, key.0
                                ),
                            );
                        }
                    }
                    Some(Err(error)) => break error_reply(&error),
                    Some(Ok(lease)) => {
                        let text = format!(
                            "free     {} is held for {}; run `ignite start {}` again",
                            lease.tree, key.0, key.0
                        );
                        hold_for_next_try(&served, &trees, key, lease, SERVED_HELD_FOR);
                        break Reply::text(Exit::Success, text);
                    }
                }
            };
            handles.finish(&finished, reply);
        });
        Ok(claim::Lease::Waiting(handle))
    }

    fn save(&self, tree: &ignite_core::ids::TreeId, ticket: &TicketId) -> Result<Saved> {
        let path = self.path(tree);
        let message = format!("wip: {ticket} saved at release\n\n{}", trees::SAVED_TRAILER);
        let branch = self.trees.config().save_branch(ticket);
        let saved = save::save(&path, self.remote(), &branch, &message)?;
        self.saved(&path, saved, tree)
    }

    fn save_stack(&self, stack: &trees::continuation::Stack) -> Result<Vec<(TicketId, Saved)>> {
        let path = self.path(&stack.request.tree);
        let saved = self.trees.save_stack(stack, &path)?;
        let into = |(ticket, saved)| Ok((ticket, self.saved(&path, saved, &stack.request.tree)?));
        saved.into_iter().map(into).collect()
    }

    fn save_for_recovery(
        &self,
        tree: &TreeId,
        ticket: &TicketId,
        session: &SessionId,
        still_orphaned: &dyn Fn() -> Result<bool>,
    ) -> Result<Option<Saved>> {
        let lease = self.trees.row(tree)?;
        let expected = self.saved_head(ticket)?;
        let path = Path::new(&lease.path);
        let branch = self.trees.config().save_branch(ticket);
        let message = format!("wip: {ticket} saved at release\n\n{}", trees::SAVED_TRAILER);
        save::save_if(
            path,
            self.remote(),
            &branch,
            &message,
            expected.as_ref(),
            &|| {
                let row = self.trees.row(tree)?;
                Ok(row.state == "leased"
                    && row.ticket.as_deref() == Some(ticket.as_str())
                    && row.session.as_deref() == Some(session.as_str())
                    && row.leased_at == lease.leased_at
                    && still_orphaned()?)
            },
        )?
        .map(|saved| self.saved(path, saved, tree))
        .transpose()
    }

    /// Fall back to the last fetched tip so a network failure cannot leave the tree leased.
    fn reset(&self, tree: &ignite_core::ids::TreeId, caller: Option<u32>) -> Result<()> {
        let tip = refs::remote_tip(self.repo(), self.remote(), &self.staging)
            .or_else(|_| refs::cached_tip(self.repo(), self.remote(), &self.staging))?;
        self.trees.release_unsaved(tree, &tip, caller).map(|_| ())
    }

    fn uncommitted(&self, tree: &TreeId) -> Result<Vec<String>> {
        save::uncommitted(&self.path(tree))
    }

    fn unlanded(
        &self,
        tree: &TreeId,
        branch: &str,
        promoted: Option<&Commit>,
    ) -> Result<Vec<String>> {
        let base = self.work_base(tree)?;
        refs::unlanded(&self.path(tree), branch, &base, promoted)
    }

    fn unique_work(&self, tree: &TreeId, branch: &str, tip: &Commit) -> Result<Unique> {
        unique::unique_work(&self.path(tree), branch, tip)
    }

    fn drop_saved(&self, ticket: &TicketId) -> Result<()> {
        if self.saved_head(ticket)?.is_none() {
            return Ok(());
        }
        push::delete(
            self.repo(),
            self.remote(),
            &self.trees.config().save_branch(ticket),
        )
    }
}

#[path = "desk_wait.rs"]
mod wait;
use wait::hold_for_next_try;

/// The trees, scheduler, server, and claims that back the [`Host`] for headless dispatch.
pub struct DaemonHost {
    pub trees: Trees,
    pub scheduler: Arc<Scheduler>,
    pub worker_ceiling: u32,
    /// The Ignite home, whose volume must have room before an ordinary worker starts.
    pub home: PathBuf,
    /// When the build queue can admit work again after its latest long wait.
    pub queue_recovery: Mutex<QueueRecovery>,
    pub claims: Arc<Claims>,
    /// The daemon's context outside any request, for releases requested by headless dispatch.
    pub ctx: Context,
    /// Set once the server exists.
    pub server: OnceLock<Weak<Server>>,
    /// The local database, for the sessions' latest check outcomes (see `dispatchd_shared`).
    pub results: Mutex<rusqlite::Connection>,
}

/// How long shedding waits for a shed session's verbs to stop before it saves the tree.
const SHED_STOP_WAIT: Duration = Duration::from_secs(20);

impl DaemonHost {
    fn server(&self) -> Option<Arc<Server>> {
        self.server.get().and_then(Weak::upgrade)
    }

    fn ticket_trees(&self) -> Result<Vec<trees::TreeStatus>> {
        Ok(self
            .trees
            .status()?
            .trees
            .into_iter()
            .filter(|tree| tree.kind == Kind::Ticket)
            .collect())
    }
}

impl Host for DaemonHost {
    fn free_ticket_trees(&self) -> u32 {
        self.trees.free_ticket_trees().unwrap_or_default()
    }

    /// The cores neither Ignite's grants nor outside work are using. A grant that leaves cores
    /// idle lends them, so they count as free.
    fn free_cores(&self) -> f64 {
        f64::from(self.scheduler.status().free_cores())
    }

    fn admit_cores(&self) -> f64 {
        f64::from(self.scheduler.shared_cores())
    }

    fn ticket_work_wait(&self) -> f64 {
        self.scheduler.longest_core_wait(&[
            ignite_core::protocol::Class::Land,
            ignite_core::protocol::Class::Agent,
        ])
    }

    /// While a rushed session's command holds or waits for cores, the ceiling is zero, so no
    /// ordinary worker starts and adds to the load the rush competes with. Regression and
    /// justiciar tickets bypass the ceiling as they always do (see [`crate::rush`]).
    fn worker_capacity(&self) -> (u32, bool, Option<u64>) {
        let (pressed, free) = self.scheduler.worker_memory();
        let ceiling = if self.scheduler.rush_busy() {
            0
        } else {
            crate::state_volume::worker_ceiling(self.worker_ceiling, &self.home)
        };
        (ceiling, pressed, free)
    }

    fn observe_queue(&self, now: Timestamp) {
        let waited = self.ticket_work_wait();
        lock(&self.queue_recovery).observe(now, waited);
    }

    fn pressure(&self, now: Timestamp) -> Option<DispatchPressure> {
        let waited = self.ticket_work_wait();
        let recovery_seconds = lock(&self.queue_recovery).observe(now, waited);
        let mut pressure = self.trees.dispatch_pressure(
            waited.floor() as u32,
            recovery_seconds,
            self.scheduler.dispatch_cpu_percent(),
        );
        pressure.shared_cores = Some(self.scheduler.shared_cores());
        pressure.idle_reserve_cores = Some(self.scheduler.idle_reserve_cores());
        Some(pressure)
    }

    fn pending_handoff(&self, session: &SessionId) -> bool {
        self.ticket_trees().is_ok_and(|trees| {
            trees.iter().any(|t| {
                t.session.as_deref() == Some(session.as_str())
                    && t.branch
                        .as_deref()
                        .is_some_and(crate::trees::continuation::pending)
            })
        })
    }

    fn ticket_holders(&self) -> Vec<(SessionId, TicketId)> {
        self.ticket_trees()
            .unwrap_or_default()
            .into_iter()
            .filter(|tree| tree.state == "leased")
            .filter_map(|tree| {
                let session = SessionId::new(tree.session?).ok()?;
                let ticket = TicketId::new(tree.ticket?).ok()?;
                Some((session, ticket))
            })
            .collect()
    }

    fn has_ticket_lease(&self, session: &SessionId, ticket: &TicketId) -> Result<bool> {
        Ok(self.ticket_trees()?.iter().any(|tree| {
            tree.session.as_deref() == Some(session.as_str())
                && tree.ticket.as_deref() == Some(ticket.as_str())
        }))
    }

    fn holds_claim(&self, session: &SessionId, ticket: &TicketId) -> bool {
        self.claims.holds_claim(session, ticket)
    }

    fn command(&self, session: &SessionId) -> Option<SessionCommand> {
        let command = self.server()?.current_command(session)?;
        let text = match &command.arg {
            Some(arg) => format!("{} {arg}", command.verb),
            None => command.verb.clone(),
        };
        Some(SessionCommand {
            command: text,
            since: command.ended_at.unwrap_or(command.started_at),
            running: command.ended_at.is_none(),
        })
    }

    fn quiet_since(&self, session: &SessionId) -> Option<Timestamp> {
        self.claims.quiet_since(session)
    }

    fn running_verbs(&self, session: &SessionId) -> Vec<RunningVerb> {
        let Some(server) = self.server() else {
            return Vec::new();
        };
        server
            .steps()
            .live()
            .iter()
            .filter(|activity| activity.work().session.as_ref() == Some(session))
            .filter_map(|activity| {
                let crate::steps::Kind::Verb(verb) = activity.kind() else {
                    return None;
                };
                let (started, step) = activity.timing();
                let handle = activity.handle();
                let work = activity.work();
                let run_limit = (verb == "run")
                    .then(|| RunLimit::for_handle(server.handles(), handle.as_ref()?, &work))
                    .flatten();
                Some(RunningVerb {
                    verb: verb.clone(),
                    ticket: work.ticket,
                    handle,
                    started,
                    step,
                    build_wait: activity.build_wait(),
                    admission_waits: activity.admission_waits(),
                    run_limit,
                })
            })
            .collect()
    }

    /// Every running verb is asked to stop first, and all of them share one wait of
    /// [`SHED_STOP_WAIT`], so that shedding many tickets does not hold the heartbeat loop long.
    fn stop_verbs(&self, session: &SessionId) -> Vec<String> {
        let Some(server) = self.server() else {
            return Vec::new();
        };
        let verbs: Vec<_> = server
            .steps()
            .live()
            .into_iter()
            .filter(|activity| activity.work().session.as_ref() == Some(session))
            .filter(|activity| matches!(activity.kind(), crate::steps::Kind::Verb(_)))
            .collect();
        let refusals: Vec<Option<String>> = verbs.iter().map(|v| v.request_stop().err()).collect();
        let deadline = Instant::now() + SHED_STOP_WAIT;
        verbs
            .iter()
            .zip(refusals)
            .map(|(activity, refused)| {
                let handle = activity
                    .handle()
                    .map_or_else(|| "a verb".to_owned(), |handle| handle.to_string());
                let left = deadline.saturating_duration_since(Instant::now());
                match refused {
                    Some(reason) => {
                        format!("warning  {handle} of {session} refused to stop: {reason}")
                    }
                    None if activity.wait_finished(left) => {
                        format!("stopped  {handle} of {session}")
                    }
                    None => format!("stopping {handle} of {session}: told to stop, still running"),
                }
            })
            .collect()
    }

    fn stop_ticket_work(&self, session: &SessionId, ticket: &TicketId) -> Result<()> {
        let lease = self.ticket_trees()?.into_iter().find(|tree| {
            tree.state == "leased"
                && tree.session.as_deref() == Some(session.as_str())
                && tree.ticket.as_deref() == Some(ticket.as_str())
        });
        let lease = lease
            .ok_or_else(|| Error::NotFound(format!("{session} holds no tree for {ticket}")))?;
        self.trees.stop_work(&lease.tree)
    }

    fn verb_finished(&self, handle: &Handle) -> bool {
        self.server()
            .is_some_and(|server| server.handles().finished(handle))
    }

    fn interrupt(&self, session: &SessionId, reply: Reply) -> bool {
        self.server()
            .is_some_and(|server| server.handles().interrupt(session, &reply) > 0)
    }

    fn check_sightings(&self, since: Timestamp) -> Vec<ignite_store::local::rows::CheckSighting> {
        let conn = self.results.lock().unwrap_or_else(PoisonError::into_inner);
        ignite_store::local::results::sightings_since(&conn, &since.to_string()).unwrap_or_default()
    }

    fn staging_tip(&self) -> Option<String> {
        let staging = &self.ctx.config.repository.staging;
        self.ctx
            .git
            .tip(staging)
            .ok()
            .map(|commit| commit.to_string())
    }

    fn known_staging_tip(&self) -> Option<String> {
        let staging = &self.ctx.config.repository.staging;
        self.ctx
            .git
            .known_tip(staging)
            .ok()
            .map(|commit| commit.to_string())
    }

    fn built(&self) -> Option<String> {
        let read = ignite_core::tipround::shared::Command::Recovery;
        let reply = self.ctx.hub.candidate_round(&read).ok()?;
        reply.built.map(|commit| commit.to_string())
    }

    fn release(
        &self,
        session: &SessionId,
        ticket: &TicketId,
        reason: &str,
        cause: ReleaseCause,
    ) -> Result<()> {
        self.claims
            .release_session(&self.ctx, session, ticket, reason, cause)
    }

    fn release_unsaved(
        &self,
        session: &SessionId,
        ticket: &TicketId,
        reason: &str,
        cause: ReleaseCause,
    ) -> Result<()> {
        self.claims
            .release_session_unsaved(&self.ctx, session, ticket, reason, cause)
    }

    fn free_lost(&self, session: &SessionId, ticket: &TicketId) -> Result<Option<String>> {
        self.claims.free_lost(session, ticket)
    }

    fn recover_claim(
        &self,
        session: &SessionId,
        ticket: &TicketId,
        reason: &str,
        still_orphaned: &dyn Fn() -> bool,
    ) -> Result<bool> {
        self.claims
            .recover_session(&self.ctx, session, ticket, reason, still_orphaned)
    }

    fn release_if(
        &self,
        session: &SessionId,
        ticket: &TicketId,
        reason: &str,
        still_stuck: &dyn Fn() -> bool,
    ) -> Result<bool> {
        self.claims.release_session_if(
            &self.ctx,
            session,
            ticket,
            reason,
            ReleaseCause::TakenBack,
            still_stuck,
        )
    }

    fn running_under(&self, root: u32, asker: Option<u32>) -> Option<Vec<u32>> {
        use ignite_os::occupants::Occupants as _;
        ignite_os::Native.live_descendants(root, asker).ok()
    }

    fn title(&self, session: &SessionId) -> Option<String> {
        let env = |name: &str| std::env::var(name).ok();
        let app_data = crate::session_title::app_data(&env)?;
        crate::session_title::title(&app_data, session.as_str(), &env)
    }

    fn ending_ticket(&self, session: &SessionId) -> bool {
        self.command(session)
            .is_some_and(|command| command.running && ends_ticket(&command.command))
            || self
                .server()
                .is_some_and(|server| server.handles().running_for(session, TICKET_ENDING_VERBS))
    }
}

/// Runs `git` in `dir` and returns its standard output.
fn git(dir: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git").arg("-C").arg(dir).args(args).output()?;
    if !output.status.success() {
        return Err(Error::Io(format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_waiting_start_is_given_up_only_after_its_client_has_been_away_a_while() {
        assert!(!abandoned(Duration::from_secs(60)));
        assert!(abandoned(WAITER_ABANDONED_AFTER));
    }

    #[test]
    fn fleet_release_reports_the_commit_count_even_without_changed_files() {
        let hub = crate::hubclient::tests::FakeHttpHub::start(|_, _, _| (200, "{}".to_owned()));
        let desk = HubDesk {
            hub: Arc::new(hub.client()),
            machine: "m-1".parse().unwrap(),
        };
        for commits in [0, 1] {
            desk.release(&ReleaseRequest {
                ticket: "work.1".parse().unwrap(),
                machine: desk.machine.clone(),
                session: "local_j".parse().unwrap(),
                note: "Checked the selected candidate.".to_owned(),
                needs: None,
                saved: Saved {
                    branch: "refs/ignite/tickets/work.1".to_owned(),
                    commits,
                    ..Saved::default()
                },
                cause: ReleaseCause::GaveUp,
                recovery: None,
                hold: None,
                restoration_refused: false,
                incompatible: None,
            })
            .unwrap();
            let request = hub.seen().pop().unwrap();
            assert_eq!(request.url, "/test/api/release");
            let body: Release = serde_json::from_str(&request.body).unwrap();
            assert_eq!(body.branch.as_deref(), Some("refs/ignite/tickets/work.1"));
            assert_eq!(body.saved_commits, Some(commits));
            assert!(body.files.is_empty());
        }
    }
}
