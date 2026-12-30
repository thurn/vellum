//! The parts of a verb's [`Context`](crate::server::Context) that need one authority on the
//! machine, as a verb process has them: commands, builds and landing trees, each asked of the
//! daemon through the host protocol.

use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;

use ignite_core::ids::{Commit, TicketId, TreeId};
use ignite_core::protocol::Class;
use ignite_core::protocol::Usage;
use ignite_core::protocol::host::{
    BorrowCores, Build, BuildReply, BuildWho, Command, ExpressBuild, ExpressBuildStage,
    HostCall as _, LeaseLanding, LeaseLandingReply, Outputs, ReleaseLanding, RequestIds,
    ReturnCores, Run, RunReply, Selected,
};
use ignite_core::traits::{
    BuildFor, BuildResult, Builds, Clock, CommandSpec, Error, Launcher, PendingGuard, Result,
    RunResult, Yields,
};

use super::link::Link;
use crate::land::env::{GateTree, LandTrees, MachineTrees, TicketTree};
use crate::land::express::{CoreLender, Loan};
use crate::steps;
use crate::supervise::Run as RunDir;

/// How often a command's wait looks whether it should be ended.
const CANCEL_POLL: Duration = Duration::from_millis(250);

/// What the remote parts share: the link, the request IDs of `host-run` and `host-build`, the
/// clock that dates each request's first ask, and the folder for notes on calls that failed.
pub struct Remote {
    pub link: Arc<Link>,
    pub ids: Arc<RequestIds>,
    pub clock: Arc<dyn Clock>,
    /// `verbs/<handle>` in the Ignite home.
    pub notes: PathBuf,
}

impl Remote {
    /// Writes `text` into a note named after `name` and returns its path, for a result whose
    /// output must name a file.
    fn note(&self, name: &str, text: &str) -> PathBuf {
        let path = self.notes.join(format!("{name}.log"));
        if let Err(error) = std::fs::write(&path, text) {
            eprintln!("ignite: cannot write {}: {error}. {text}", path.display());
        }
        path
    }

    /// Asks for `call`'s build. Work that its gate may leave (`steps::leave`) stops waiting for
    /// the answer as soon as it is left, although the daemon holds each `host-build` for up to
    /// `Timing::block`: a refusal would otherwise wait that long for a build it does not need.
    fn build_call(self: &Arc<Self>, call: &Build) -> Result<BuildReply> {
        if steps::leave::flags().is_empty() {
            return self.link.build(call);
        }
        let (answer, answered) = mpsc::channel();
        let (remote, asked, activity) = (Arc::clone(self), call.clone(), steps::current());
        std::thread::spawn(move || {
            let _entered = activity.as_ref().map(steps::Activity::enter);
            let reply = remote.link.build(&asked);
            // The gate may have left before the daemon heard of the build, and said so too early.
            if answer.send(reply).is_err() {
                remote.link.leave_build(&asked.request_id);
            }
        });
        loop {
            match answered.recv_timeout(CANCEL_POLL) {
                Ok(reply) => return reply,
                Err(mpsc::RecvTimeoutError::Timeout) if !steps::leave::left() => {}
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    return Ok(BuildReply::Waiting {
                        what: format!("the build of {}", call.product),
                    });
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    return Err(Error::Io("the thread asking for a build ended".to_owned()));
                }
            }
        }
    }
}

/// The waits a call shows in the verb's step while the daemon answers `waiting`: one at a
/// time, replaced when what it waits for changes.
#[derive(Default)]
struct ShownWait {
    shown: Option<(String, steps::Waiting)>,
}

impl ShownWait {
    fn show(&mut self, what: String) {
        if self.shown.as_ref().is_none_or(|(old, _)| *old != what) {
            self.shown = None;
            let guard = steps::waiting(&what);
            self.shown = Some((what, guard));
        }
    }
}

/// [`Launcher`] that starts each command through the daemon (`host-run`) and then waits for it
/// here: a shared lock on the run's `lock` and its `result.json`, as for an adopted run.
pub struct RemoteLauncher(pub Arc<Remote>);

impl RemoteLauncher {
    fn failed(&self, request: &str, why: &str) -> RunResult {
        RunResult {
            exit: None,
            output: self.0.note(&format!("run-{request}"), why),
            usage: Usage::default(),
            hung: false,
        }
    }

    /// Runs `spec`'s command, waiting for its cores without `held` (see `crate::host::handoff`).
    fn run_with(
        &self,
        spec: &CommandSpec,
        held: Option<&dyn Yields>,
        cancelled: &(dyn Fn() -> bool + Sync),
    ) -> RunResult {
        let remote = &self.0;
        let mut call = Run {
            handle: remote.link.handle().clone(),
            request_id: remote.ids.next(),
            first_asked_at: remote.clock.now(),
            spec: Command::from(spec),
            outputs: held.map(|_| Outputs::Held),
        };
        let counter = call.request_id.counter().to_string();
        let mut wait = ShownWait::default();
        let run = loop {
            if steps::stop_requested() || cancelled() {
                if call.outputs == Some(Outputs::Lent) {
                    // Its cores may come at any moment and would wait for this process.
                    call.outputs = Some(Outputs::Busy);
                    let _ = remote.link.run(&call);
                }
                return self.failed(&counter, "the command was not started: it was cancelled");
            }
            match (remote.link.run(&call), held) {
                (Ok(RunReply::Started { run }), _) => {
                    // A daemon rolled back to a release that lends nothing starts it unasked.
                    if let (Some(Outputs::Lent), Some(held)) = (call.outputs, held)
                        && !held.take_back()
                    {
                        held.wait_for_turn();
                    }
                    break run;
                }
                (Ok(RunReply::Lend { what }), Some(held)) => {
                    held.give_up();
                    call.outputs = Some(Outputs::Lent);
                    wait.show(what);
                }
                (Ok(RunReply::Granted), Some(held)) => {
                    if held.take_back() {
                        call.outputs = Some(Outputs::Held);
                        continue;
                    }
                    call.outputs = Some(Outputs::Busy);
                    if let Err(error) = remote.link.run(&call) {
                        return self.failed(&counter, &format!("cannot reach the daemon: {error}"));
                    }
                    wait = ShownWait::default();
                    if !held.wait_for_turn() {
                        return self.failed(
                            &counter,
                            "the command was not started: its build outputs were not free",
                        );
                    }
                    call.outputs = Some(Outputs::Held);
                }
                (Ok(RunReply::Waiting { what } | RunReply::Lend { what }), _) => wait.show(what),
                (Ok(RunReply::Granted), None) => {
                    return self
                        .failed(&counter, "the daemon asked for outputs it was not offered");
                }
                (Ok(RunReply::Refused { reason }), _) => {
                    // The daemon may have stopped this verb before the mirror thread polled.
                    let _ = remote.link.poll();
                    return self.failed(&counter, &format!("the daemon refused it: {reason}"));
                }
                (Err(error), _) => {
                    return self.failed(&counter, &format!("cannot reach the daemon: {error}"));
                }
            }
        };
        drop(wait);
        let result = wait_for(&RunDir::at(run), &|| steps::stop_requested() || cancelled());
        // The daemon ends a running command as soon as it receives a stop, before the mirror
        // thread's next poll reaches this process. Sync the stop state before returning a
        // non-zero exit so callers treat it as a stop rather than a failed command.
        if result.exit != Some(0) {
            let _ = remote.link.poll();
        }
        result
    }
}

impl Launcher for RemoteLauncher {
    fn cores_wanted(&self) -> bool {
        self.0.link.cores_wanted()
    }

    fn run(&self, spec: &CommandSpec) -> RunResult {
        self.run_until(spec, &|| false)
    }

    fn run_until(&self, spec: &CommandSpec, cancelled: &(dyn Fn() -> bool + Sync)) -> RunResult {
        self.run_with(spec, None, cancelled)
    }

    fn run_until_yielding(
        &self,
        spec: &CommandSpec,
        held: &dyn Yields,
        cancelled: &(dyn Fn() -> bool + Sync),
    ) -> RunResult {
        self.run_with(spec, Some(held), cancelled)
    }
}

/// Waits for the command in `run`, ending it once `stop` turns true. The daemon also ends the
/// commands of a verb that was asked to stop.
fn wait_for(run: &RunDir, stop: &dyn Fn() -> bool) -> RunResult {
    let (done, result) = mpsc::channel();
    let waited = run.clone();
    std::thread::spawn(move || {
        let _ = done.send(waited.wait());
    });
    let mut ended = false;
    loop {
        match result.recv_timeout(CANCEL_POLL) {
            Ok(result) => return result,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if !ended && stop() {
                    let _ = run.end();
                    ended = true;
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                return RunResult {
                    exit: None,
                    output: run.dir().join("output.log"),
                    usage: Usage::default(),
                    hung: false,
                };
            }
        }
    }
}

/// Whether a tree has built a product before (see [`Builds::has_built`]).
pub type HasBuilt = Arc<dyn Fn(&TreeId, &str) -> bool + Send + Sync>;

mod staged;

/// A verb knows which families it is about to list or run. The guard for
/// that group owns the selections, so the next group cannot inherit them.
struct Staged {
    tree: TreeId,
    requests: Vec<(String, Vec<String>, BuildFor)>,
}

/// [`Builds`] that makes products current through the daemon's build manager (`host-build`).
pub struct RemoteBuilds {
    pub remote: Arc<Remote>,
    /// Whether a tree has built a product before (see [`Builds::has_built`]), answered from
    /// what the daemon records and what is on disk.
    pub has_built: HasBuilt,
    staged: Mutex<Vec<Weak<Staged>>>,
}

impl RemoteBuilds {
    pub fn new(remote: Arc<Remote>, has_built: HasBuilt) -> Self {
        Self {
            remote,
            has_built,
            staged: Mutex::default(),
        }
    }
}

impl Builds for RemoteBuilds {
    fn stage_pending(
        &self,
        tree: &TreeId,
        requests: &[(String, Vec<String>, BuildFor)],
    ) -> PendingGuard {
        self.stage(tree, requests)
    }

    fn express_build(&self, tree: &Path, output: &Path, stage: ExpressBuildStage) -> Result<()> {
        let remote = &self.remote;
        if remote.link.hello()?.protocol < ExpressBuild::SINCE {
            // A verb process can outlive a daemon rollback.
            return Ok(());
        }
        let request = ExpressBuild {
            handle: remote.link.handle().clone(),
            request_id: remote.ids.next(),
            tree: tree.to_owned(),
            output: output.to_owned(),
            stage,
        };
        let mut wait = ShownWait::default();
        loop {
            match remote.link.express_build(&request)? {
                BuildReply::Waiting { what } => wait.show(what),
                _ => return Ok(()),
            }
        }
    }

    fn ensure(&self, tree: &TreeId, product: &str, packages: &[String]) -> BuildResult {
        let who = BuildFor {
            class: steps::class().unwrap_or(Class::Agent),
            ticket: steps::ticket(),
            session: steps::session(),
            retry_failure: false,
            reserve: None,
            sweep_cores: None,
            family: None,
        };
        self.ensure_for(tree, product, packages, &who)
    }

    fn ensure_for(
        &self,
        tree: &TreeId,
        product: &str,
        packages: &[String],
        who: &BuildFor,
    ) -> BuildResult {
        self.ask_build(tree, product, packages, who, None, &[], None)
    }

    fn ensure_tests(
        &self,
        tree: &TreeId,
        product: &str,
        packages: &[String],
        tests: &ignite_core::inputs::TestTargets,
        who: &BuildFor,
    ) -> BuildResult {
        self.ask_build(tree, product, packages, who, None, &[], Some(tests))
    }

    fn ensure_pair(
        &self,
        tree: &TreeId,
        product: &str,
        packages: &[String],
        next: &[String],
        who: &BuildFor,
    ) -> BuildResult {
        self.ask_build(tree, product, packages, who, None, next, None)
    }

    fn counted(&self, tree: &TreeId, product: &str, crates: &[String]) -> Result<BuildResult> {
        let who = BuildFor {
            class: steps::class().unwrap_or(Class::Agent),
            ticket: steps::ticket(),
            session: steps::session(),
            retry_failure: true,
            reserve: None,
            sweep_cores: None,
            family: None,
        };
        Ok(self.ask_build(tree, product, &[], &who, Some(crates.to_owned()), &[], None))
    }

    /// Asks the daemon (`host-selected`), whose build manager compares the subset's features with
    /// the whole workspace's, so that a listing or a run selects what the daemon's build built.
    /// When the daemon cannot be reached or does not know the call, the packages asked for are
    /// selected, as for any [`Builds`] that cannot tell.
    fn selected(&self, tree: &TreeId, product: &str, packages: &[String]) -> Vec<String> {
        let call = Selected {
            verify_inputs: false,
            handle: self.remote.link.handle().clone(),
            tree: tree.clone(),
            product: product.to_owned(),
            packages: packages.to_vec(),
        };
        match self.remote.link.selected(&call) {
            Ok(reply) => reply.packages,
            Err(_) => packages.to_vec(),
        }
    }

    fn current(&self, tree: &TreeId, product: &str, packages: &[String]) -> bool {
        let call = Selected {
            verify_inputs: true,
            handle: self.remote.link.handle().clone(),
            tree: tree.clone(),
            product: product.to_owned(),
            packages: packages.to_vec(),
        };
        self.remote
            .link
            .selected(&call)
            .is_ok_and(|reply| reply.current)
    }

    fn has_built(&self, tree: &TreeId, product: &str) -> bool {
        (self.has_built)(tree, product)
    }
}

/// [`LandTrees`] for a verb process: landing trees are leased and freed through the daemon
/// (`host-lease-landing`, `host-release-landing`), owned by the verb's handle; everything else
/// reads and acts on the machine's trees as the daemon would.
pub struct RemoteLandTrees<T = MachineTrees> {
    pub remote: Arc<Remote>,
    pub local: T,
    pub cloud: bool,
}

impl<T> RemoteLandTrees<T> {
    /// Leases a landing tree through the daemon (`host-lease-landing`).
    fn lease_remote(
        &self,
        holder: &str,
        at: &Commit,
        keep_free: usize,
        products: Option<Vec<String>>,
        priority: Option<bool>,
    ) -> Result<Option<GateTree>> {
        let call = LeaseLanding {
            handle: self.remote.link.handle().clone(),
            holder: holder.to_owned(),
            commit: at.clone(),
            keep_free: u32::try_from(keep_free).unwrap_or(u32::MAX),
            products,
            priority,
        };
        Ok(match self.remote.link.lease_landing(&call)? {
            LeaseLandingReply::Leased { tree, path, .. } => Some(GateTree { tree, path }),
            LeaseLandingReply::Busy => None,
        })
    }
}

impl<T: LandTrees> LandTrees for RemoteLandTrees<T> {
    // The original ticket lease lives in the same local database even
    // when the parent gate uses a remote host lease on a spare tree.
    fn lease_stamp(&self, tree: &TreeId) -> Result<String> {
        self.local.lease_stamp(tree)
    }
    fn continuation(&self, tree: &TreeId) -> Result<crate::trees::continuation::Lease> {
        self.local.continuation(tree)
    }
    fn transfer(
        &self,
        from: &TicketId,
        stack: &crate::trees::continuation::Stack,
        bundle: bool,
    ) -> Result<()> {
        self.local.transfer(from, stack, bundle)
    }
    fn end_stack(
        &self,
        stack: &crate::trees::continuation::Stack,
        ticket: &TicketId,
        branch: &str,
    ) -> Result<()> {
        self.local.end_stack(stack, ticket, branch)
    }
    fn save_stack(
        &self,
        stack: &crate::trees::continuation::Stack,
        path: &Path,
    ) -> Result<Vec<String>> {
        self.local.save_stack(stack, path)
    }
    fn commit_paths(
        &self,
        path: &Path,
        from: &Commit,
        to: &Commit,
    ) -> Result<Vec<ignite_git::changed::CommitPaths>> {
        self.local.commit_paths(path, from, to)
    }

    fn dispatch_pressure(
        &self,
    ) -> Result<Option<ignite_core::dispatch_pressure::DispatchPressure>> {
        if self.cloud {
            return Ok(None);
        }
        self.remote
            .link
            .dispatch_pressure()
            .map(Some)
            .ok_or_else(|| {
                Error::Unreachable("the daemon's admission snapshot is unavailable".to_owned())
            })
    }

    fn ticket_tree(&self, tree: &TreeId) -> Result<Option<TicketTree>> {
        self.local.ticket_tree(tree)
    }

    fn branch(&self, path: &Path) -> Result<Option<String>> {
        self.local.branch(path)
    }

    fn head(&self, path: &Path) -> Result<Commit> {
        self.local.head(path)
    }

    fn uncommitted(&self, path: &Path) -> Result<Vec<String>> {
        self.local.uncommitted(path)
    }

    fn commits(&self, path: &Path, from: &Commit, to: &Commit) -> Result<Vec<Commit>> {
        self.local.commits(path, from, to)
    }

    fn subjects(&self, path: &Path, from: &Commit, to: &Commit) -> Result<Vec<String>> {
        self.local.subjects(path, from, to)
    }

    fn is_ancestor(&self, path: &Path, ancestor: &Commit, descendant: &Commit) -> Result<bool> {
        self.local.is_ancestor(path, ancestor, descendant)
    }

    fn lease_landing_keeping(
        &self,
        holder: &str,
        at: &Commit,
        keep_free: usize,
    ) -> Result<Option<GateTree>> {
        self.lease_remote(holder, at, keep_free, None, None)
    }

    fn lease_landing_for_products(
        &self,
        holder: &str,
        at: &Commit,
        products: &[String],
    ) -> Result<Option<GateTree>> {
        self.lease_remote(holder, at, 0, Some(products.to_vec()), None)
    }

    fn lease_landing_for_products_keeping(
        &self,
        holder: &str,
        at: &Commit,
        products: &[String],
        keep_free: usize,
    ) -> Result<Option<GateTree>> {
        self.lease_remote(holder, at, keep_free, Some(products.to_vec()), None)
    }

    fn lease_landing_for_replay(
        &self,
        holder: &str,
        at: &Commit,
        products: &[String],
    ) -> Result<Option<GateTree>> {
        let products = (!products.is_empty()).then(|| products.to_vec());
        self.lease_remote(holder, at, 0, products, Some(true))
    }

    fn cancel_landing_wait(&self, holder: &str) -> Result<()> {
        let placeholder = Commit::new("0".repeat(40)).expect("40 hex zeros is a commit");
        let _ = self.lease_remote(holder, &placeholder, usize::MAX, None, Some(false))?;
        Ok(())
    }

    fn replay_waits(&self) -> bool {
        self.remote.link.replay_waits()
    }

    fn landing_holders(&self) -> Result<Vec<String>> {
        self.local.landing_holders()
    }

    fn release_landing(&self, tree: &TreeId, built_at: Option<&Commit>) -> Result<()> {
        let call = ReleaseLanding {
            handle: self.remote.link.handle().clone(),
            tree: tree.clone(),
            built: built_at.cloned(),
        };
        self.remote.link.release_landing(&call).map(|_| ())
    }

    fn seed_for_gate(
        &self,
        tree: &TreeId,
        built: &Commit,
        at: &Commit,
        outputs: &[String],
    ) -> Option<String> {
        if self.cloud {
            return self.local.seed_for_gate(tree, built, at, outputs);
        }
        None
    }

    fn ticket_builds_less(
        &self,
        ticket: &TreeId,
        built: Option<&Commit>,
        head: &Commit,
        change: &[String],
    ) -> Result<bool> {
        self.local.ticket_builds_less(ticket, built, head, change)
    }

    fn release_ticket(&self, tree: &TreeId, park_at: &Commit, caller: Option<u32>) -> Result<()> {
        self.local.release_ticket(tree, park_at, caller)
    }

    fn delete_saved(&self, ticket: &TicketId) -> Result<()> {
        self.local.delete_saved(ticket)
    }

    fn publish_protected(&self, path: &Path, ticket: &TicketId, commit: &Commit) -> Result<()> {
        self.local.publish_protected(path, ticket, commit)
    }

    fn withdraw_protected(&self, ticket: &TicketId) -> Result<()> {
        self.local.withdraw_protected(ticket)
    }
}

/// [`CoreLender`] over the daemon's `host-borrow-cores` and `host-return-cores`. A daemon that
/// does not know the calls, or cannot be reached, lends nothing, and the express run keeps its
/// reserved cores.
pub struct RemoteLender(pub Arc<Remote>);

impl CoreLender for RemoteLender {
    fn borrow(&self, wanted: u32) -> Option<Loan> {
        let call = BorrowCores {
            handle: self.0.link.handle().clone(),
            cores: wanted,
        };
        let reply = self.0.link.borrow_cores(&call).ok()?;
        Some(Loan {
            grant: reply.grant?,
            cores: reply.cores.min(wanted),
        })
    }

    fn give_back(&self, loan: &Loan) {
        let call = ReturnCores {
            handle: self.0.link.handle().clone(),
            grant: loan.grant,
        };
        let _ = self.0.link.return_cores(&call);
    }
}

impl RemoteBuilds {
    #[allow(clippy::too_many_arguments)]
    fn ask_build(
        &self,
        tree: &TreeId,
        product: &str,
        packages: &[String],
        who: &BuildFor,
        count_crates: Option<Vec<String>>,
        next: &[String],
        tests: Option<&ignite_core::inputs::TestTargets>,
    ) -> BuildResult {
        let remote = &self.remote;
        let peer = if tests.is_none() && next.is_empty() && count_crates.is_none() {
            self.peer(tree, product, packages, who).unwrap_or_default()
        } else {
            staged::Peer {
                packages: next.to_vec(),
                program: None,
            }
        };
        let call = Build {
            handle: remote.link.handle().clone(),
            request_id: remote.ids.next(),
            first_asked_at: remote.clock.now(),
            tree: tree.clone(),
            product: product.to_owned(),
            packages: packages.to_vec(),
            who: who.into(),
            count_crates,
            test_targets: tests.cloned().unwrap_or_default(),
            next_packages: peer.packages,
            next_program: peer.program,
        };
        let mut wait = ShownWait::default();
        loop {
            // A landing's gate stops itself when the `staging` tip that moved conflicts with
            // the change or already holds it (`land/watch.rs`). That stop is the verb's own: the
            // daemon's activity for the handle never hears of it. From 2026-12-09 to 2026-12-11,
            // 19 landings on two machines kept waiting for such builds, a median of 6 minutes
            // after the tip conflicted and up to 25, and spent about 5 core-hours on them. Each
            // `host-build` blocks for at most `Timing::block`, so the verb stops waiting within
            // one block. A gate that no longer needs a build for its listing leaves it in the
            // same way.
            //
            // The daemon has to be told, or it goes on with the build until the verb finishes.
            // After a lint failure the landing compares the lint at its base, which is a build
            // too. In nine hours of December 28, 2026, 17 such comparisons in cloud containers
            // waited about 47 minutes for disk space, behind the build their landing had left.
            let left = steps::leave::left();
            if left || steps::stop_requested() {
                remote.link.leave_build(&call.request_id);
                let name = format!("build-{}", call.request_id.counter());
                let why = format!(
                    "{}stopped waiting to build {product} in {tree}: {}",
                    crate::build::NOT_STARTED,
                    if left {
                        "the gate no longer needs it"
                    } else {
                        "the verb was asked to stop"
                    }
                );
                return BuildResult::Failed {
                    output: remote.note(&name, &why),
                    usage: Usage::default(),
                };
            }
            match remote.build_call(&call) {
                Ok(BuildReply::Waiting { what }) => wait.show(what),
                Ok(reply) => {
                    // The daemon ends an in-flight build as soon as it receives a stop, before
                    // the mirror thread's next poll reaches this process. Sync the stop state
                    // before returning a failure so callers treat it as a stop rather than a
                    // broken build.
                    if matches!(reply, BuildReply::Failed { .. }) {
                        let _ = remote.link.poll();
                    }
                    return reply
                        .into_result()
                        .expect("only a waiting build has no result");
                }
                Err(error) => {
                    let name = format!("build-{}", call.request_id.counter());
                    let why = format!("cannot build {product} in {tree}: {error}");
                    return BuildResult::Failed {
                        output: remote.note(&name, &why),
                        usage: Usage::default(),
                    };
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trees::continuation::{Phase, Stack};
    use crate::verbproc::tests::{T0, timing};
    use ignite_core::{
        fakes::{FakeClock, FakeHost},
        protocol::{
            host::{Hello, PROTOCOL_VERSION},
            hub::{StackAction, StackRequest},
        },
    };

    fn remote(host: Arc<FakeHost>) -> Arc<Remote> {
        let handle = ignite_core::ids::Handle::new("L-99").unwrap();
        Arc::new(Remote {
            link: Arc::new(Link::new(
                host,
                Hello {
                    handle: handle.clone(),
                    protocol: PROTOCOL_VERSION,
                    executable: "1a2b3c4".to_owned(),
                    pid: 42,
                },
                timing(),
            )),
            ids: Arc::new(RequestIds::new(handle)),
            clock: Arc::new(FakeClock::new(T0)),
            notes: PathBuf::new(),
        })
    }

    mod pairs;

    /// The daemon answers a waiting build only every half minute, which is too long for a gate
    /// that is refused meanwhile.
    #[test]
    fn a_gate_stops_waiting_for_a_build_it_has_left() {
        let host = Arc::new(FakeHost::default());
        let tree = TreeId::new("tree-01").unwrap();
        let what = "a core".to_owned();
        host.script_build(&tree, "tests", BuildReply::Waiting { what });
        let notes = ignite_core::test_files::temp_dir().join("left-build-notes");
        std::fs::create_dir_all(&notes).unwrap();
        let mut asking = remote(host.clone());
        Arc::get_mut(&mut asking).unwrap().notes = notes;
        let builds = RemoteBuilds::new(asking, Arc::new(|_, _| true));
        let left = steps::leave::Leave::default();
        let result = std::thread::scope(|scope| {
            let asked = scope.spawn(|| {
                let _left = steps::leave::enter(std::slice::from_ref(&left));
                builds.ensure(&tree, "tests", &[])
            });
            left.store(true, std::sync::atomic::Ordering::SeqCst);
            asked.join().unwrap()
        });
        let BuildResult::Failed { output, .. } = result else {
            panic!("{result:?}");
        };
        let note = std::fs::read_to_string(output).unwrap();
        assert!(note.contains("the gate no longer needs it"), "{note}");
        // The daemon hears which build it can end.
        let calls = host.calls();
        let (_, told) = calls
            .iter()
            .find(|(verb, _)| verb == "host-leave-build")
            .expect("the daemon was told");
        assert_eq!(told["request_id"], "L-99#1");
    }

    #[test]
    fn a_land_process_uses_the_local_checkout_marker_across_handoffs() {
        let remote = remote(Arc::new(FakeHost::default()));
        let local = crate::land::TestTrees::default();
        local.continuation.lock().unwrap().bundle = true;
        let trees = RemoteLandTrees {
            remote,
            local,
            cloud: false,
        };
        let tree = TreeId::new("tree-01").unwrap();
        assert!(trees.continuation(&tree).unwrap().bundle);
        let base = Commit::new("a".repeat(40)).unwrap();
        let state = Stack {
            request: StackRequest {
                machine: "m-1".parse().unwrap(),
                session: "local_a".parse().unwrap(),
                tree: tree.clone(),
                parent: "t.1".parse().unwrap(),
                commit: base.clone(),
                action: StackAction::Begin,
                pressure: None,
            },
            leased_at: trees.lease_stamp(&tree).unwrap(),
            parent_branch: "topic".to_owned(),
            child: "t.2".parse().unwrap(),
            child_branch: "child".to_owned(),
            base,
            phase: Phase::Running,
        };
        trees.transfer(&state.request.parent, &state, true).unwrap();
        assert_eq!(
            trees.continuation(&tree).unwrap().stack.unwrap().child,
            state.child
        );
    }
}
