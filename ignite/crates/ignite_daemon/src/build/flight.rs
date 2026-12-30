//! The record of a running build: the result that requests joined to it wait for, and the
//! guard that frees its output directories however the build ends.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock, PoisonError, Weak};
use std::time::Duration;

use ignite_core::ids::InputHash;
use ignite_core::time::Timestamp;
use ignite_core::traits::BuildResult;

use super::pending::Waiting;
use super::store::Change;
use super::{BuildManager, Plan, Request, State, lock, outputs_overlap};
use crate::steps::leave::Kept;
use crate::steps::{Activity, Kind};

/// How often a request waiting on another build checks whether its own work was asked to stop.
pub(super) const STOP_RECHECK: Duration = Duration::from_millis(250);

/// One running build that other requests can wait for, and the outputs it reserves.
pub(super) struct Flight {
    pub(super) outputs: Vec<String>,
    owner: Option<String>,
    pub(super) progress: Arc<BuildProgress>,
    /// The work that started the build when that work only guesses at what a tree's holder
    /// will need ([`is_prebuild`]), which a holder's own build may stop.
    pub(super) guess: Option<Arc<Activity>>,
    result: Mutex<Option<BuildResult>>,
    adopted: bool,
    done: Condvar,
    /// The requests that joined the build and wait for it.
    waiters: AtomicU32,
    /// The build was ended because nobody wanted it, so its failure says nothing about the
    /// product, and a request that joined it too late builds for itself.
    abandoned: AtomicBool,
    /// The build waits for commands that read its outputs, or for cores (`queued`), so it
    /// reserves none of its outputs. It changes only under the manager's state lock.
    aside: AtomicBool,
    /// Another build of the tree that shares a directory has succeeded while this one stood
    /// aside, so it may have made this build's product too.
    passed: AtomicBool,
    /// The program this build makes, when it can also make the programs that later requests ask
    /// for while it waits for cores.
    pub(super) program: Option<Waiting>,
    /// The programs this landing's integration tests may link. This only orders
    /// requests. The tests still have to publish a matching snapshot.
    pub(super) test_programs: OnceLock<Vec<super::growth::FlightKey>>,
}

/// What a build that stands aside finds when it asks for its outputs again.
pub(super) enum Turn {
    /// They are free now. The build still has to claim them.
    Ours,
    /// Commands still read them.
    Readers,
    /// Another build that shares a directory went first.
    Build(Arc<Flight>, Request),
}

impl Kept for Flight {
    fn kept(&self, stopped: bool) -> bool {
        if self.abandoned.load(Ordering::SeqCst) {
            return false;
        }
        let kept = !stopped && self.waiters.load(Ordering::SeqCst) > 0;
        if !kept {
            self.abandoned.store(true, Ordering::SeqCst);
        }
        kept
    }
}

impl Flight {
    pub(super) fn new(
        outputs: Vec<String>,
        owner: Option<String>,
        activity: Option<&Arc<Activity>>,
    ) -> Self {
        Self {
            outputs,
            owner,
            progress: Arc::new(BuildProgress::new(activity)),
            guess: activity.filter(|owner| is_prebuild(owner)).cloned(),
            result: Mutex::default(),
            adopted: false,
            done: Condvar::new(),
            waiters: AtomicU32::new(0),
            abandoned: AtomicBool::new(false),
            aside: AtomicBool::new(false),
            passed: AtomicBool::new(false),
            program: None,
            test_programs: OnceLock::new(),
        }
    }

    pub(super) fn adopted(outputs: Vec<String>, owner: String) -> Self {
        Self {
            adopted: true,
            ..Self::new(outputs, Some(owner), None)
        }
    }

    pub(super) fn describe(&self, request: &Request) -> String {
        let mut description = format!("the build of {} in {}", request.product, request.tree);
        if let Some(owner) = &self.owner {
            use std::fmt::Write as _;
            let _ = write!(description, " ({owner})");
        }
        description
    }

    /// Lets others have the outputs. Called under the manager's state lock.
    pub(super) fn lend(&self) {
        self.aside.store(true, Ordering::SeqCst);
    }

    /// Whether the build waits for readers or cores and lets others have its outputs meanwhile.
    pub(super) fn stands_aside(&self) -> bool {
        self.aside.load(Ordering::SeqCst)
    }

    /// Whether a build that went first has succeeded since the last call.
    pub(super) fn take_passed(&self) -> bool {
        self.passed.swap(false, Ordering::SeqCst)
    }

    pub(super) fn overlaps(&self, outputs: &[String]) -> bool {
        outputs
            .iter()
            .any(|dir| self.outputs.iter().any(|held| outputs_overlap(held, dir)))
    }

    /// Frees resources for a build the tree's holder actually requested.
    pub(super) fn stop_guess(&self, held: &Request, requested: &Request) {
        if let Some(guess) = &self.guess
            && !guess.stop_requested()
            && guess.request_stop().is_ok()
        {
            eprintln!(
                "ignite: stopped {} so that {} builds first",
                self.describe(held),
                requested.product
            );
        }
    }

    /// Counts a request that keeps the build going when the one that started it is gone
    /// ([`Kept`]). The request calls it while it holds the manager's state, and then
    /// [`Flight::join`]. When `join` counted it, after the state was released, a build whose
    /// requester left in between was ended although a request had joined it.
    pub(super) fn add_waiter(&self) {
        self.waiters.fetch_add(1, Ordering::SeqCst);
    }

    /// [`Flight::wait`] for a request that [`Flight::add_waiter`] counted.
    pub(super) fn join(&self, stopped: &dyn Fn() -> bool) -> Option<BuildResult> {
        let result = self.wait(stopped);
        self.waiters.fetch_sub(1, Ordering::SeqCst);
        result
    }

    /// Whether `result` is a failure only because nobody wanted the build when it was ended.
    pub(super) fn ended_unbuilt(&self, result: Option<&BuildResult>) -> bool {
        matches!(result, Some(BuildResult::Failed { .. })) && self.abandoned.load(Ordering::SeqCst)
    }

    /// Waits for the build's result. Returns `None` once `stopped` is true, which is asked every
    /// [`STOP_RECHECK`], so a request whose work is stopped does not wait for the whole build.
    pub(super) fn wait(&self, stopped: &dyn Fn() -> bool) -> Option<BuildResult> {
        let mut result = lock(&self.result);
        loop {
            if let Some(finished) = result.as_ref() {
                if self.adopted && matches!(finished, BuildResult::Built { .. }) {
                    // The requester that started this build went away with the old daemon.
                    // Let the first waiter report its cost, once.
                    return result.replace(BuildResult::Current);
                }
                return Some(finished.clone());
            }
            if stopped() {
                return None;
            }
            result = self
                .done
                .wait_timeout(result, STOP_RECHECK)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }

    fn finish(&self, result: BuildResult) {
        lock(&self.progress.observed).finished = true;
        *lock(&self.result) = Some(match result {
            // For a live build, the owner reports the cost. Joined requests can proceed
            // with the same outputs without recording another build.
            BuildResult::Built { .. } if !self.adopted => BuildResult::Current,
            result => result,
        });
        self.done.notify_all();
    }
}

/// Evidence specific to a build reservation or supervised command. A waiter can still name
/// the owner after it disappears, but only a live owner can advance the stall clock.
pub(crate) struct BuildProgress {
    owner: Option<Weak<Activity>>,
    run: Option<crate::supervise::Run>,
    observed: Mutex<Observed>,
}

#[derive(Default)]
struct Observed {
    units: Option<GrowingFile>,
    output: Option<GrowingFile>,
    report: Option<(PathBuf, Option<String>)>,
    started: bool,
    finished: bool,
    last_at: Option<Timestamp>,
}

struct GrowingFile {
    path: PathBuf,
    bytes: u64,
}

impl GrowingFile {
    fn new(path: &Path) -> Self {
        Self {
            path: path.to_owned(),
            bytes: 0,
        }
    }

    fn grew(&mut self) -> bool {
        let Ok(metadata) = std::fs::metadata(&self.path) else {
            return false;
        };
        let bytes = metadata.len();
        let grew = bytes > self.bytes;
        self.bytes = self.bytes.max(bytes);
        grew
    }
}

impl BuildProgress {
    pub(crate) fn new(owner: Option<&Arc<Activity>>) -> Self {
        Self {
            owner: owner.map(Arc::downgrade),
            run: None,
            observed: Mutex::default(),
        }
    }

    pub(crate) fn supervised(
        run: &crate::supervise::Run,
        spec: &crate::supervise::SpecFile,
    ) -> Self {
        let path = |key| {
            spec.env
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, path)| PathBuf::from(path))
        };
        let progress = Self {
            run: Some(run.clone()),
            ..Self::new(None)
        };
        if let Some(units) = path(super::UNITS_ENV) {
            progress.watch_units(&units);
        }
        progress.watch_output(&run.output_path());
        lock(&progress.observed).report =
            path(crate::supervise::PROGRESS_ENV).map(|path| (path, None));
        progress
    }

    pub(super) fn watch_units(&self, path: &Path) {
        let mut observed = lock(&self.observed);
        observed.units = Some(GrowingFile::new(path));
        observed.output = None;
    }

    pub(super) fn watch_output(&self, path: &Path) {
        let mut observed = lock(&self.observed);
        observed.output = Some(GrowingFile::new(path));
        observed.started = true;
    }

    pub(crate) fn last_at(&self, now: Timestamp) -> Option<Timestamp> {
        let mut observed = lock(&self.observed);
        if observed.finished
            || self.run.as_ref().is_some_and(|run| !run.is_running())
            || self
                .owner
                .as_ref()
                .is_some_and(|owner| owner.upgrade().is_none_or(|owner| owner.is_finished()))
        {
            return observed.last_at;
        }
        let started = std::mem::take(&mut observed.started);
        let output = observed.output.as_mut().is_some_and(GrowingFile::grew);
        let units = observed.units.as_mut().is_some_and(GrowingFile::grew);
        let reported = observed.report.as_mut().is_some_and(|(path, old)| {
            let line = crate::supervise::read_progress(path);
            if line.is_none() || line == *old {
                return false;
            }
            *old = line;
            true
        });
        if started || output || units || reported {
            observed.last_at = Some(now);
        }
        observed.last_at
    }
}

/// A build in progress: the output directories it holds and the flight that joiners wait on.
/// [`FlightGuard::finish`] ends it with the build's result. Dropped without that call, as when
/// the build panics, it frees the directories and ends the flight with a failure, so that no
/// later request waits on a build that no longer runs.
pub(super) struct FlightGuard<'a> {
    pub(super) manager: &'a BuildManager,
    request: Request,
    hash: InputHash,
    pub(super) flight: Arc<Flight>,
    finished: bool,
}

impl<'a> FlightGuard<'a> {
    pub(super) fn new(
        manager: &'a BuildManager,
        request: Request,
        hash: InputHash,
        flight: Arc<Flight>,
    ) -> Self {
        Self {
            manager,
            request,
            hash,
            flight,
            finished: false,
        }
    }

    pub(super) fn progress(&self) -> &BuildProgress {
        &self.flight.progress
    }

    pub(super) fn command_owner(&self) -> crate::trees::CommandOwner {
        crate::trees::CommandOwner::new(
            self.flight.describe(&self.request),
            self.flight.progress.clone(),
        )
    }

    /// Gives up the reserved outputs and room while commands read the outputs, and wakes the
    /// builds that wait for them.
    pub(super) fn stand_aside(&self) {
        let key = self.key();
        let mut state = lock(&self.manager.state);
        state.release_room(&key, false);
        // Its end frees no space for a build that goes first, which would otherwise wait for
        // this one while this one waits for it.
        state.waiting_for_room.insert(key);
        self.flight.lend();
        drop(state);
        self.manager.ended.notify_all();
    }

    /// When both builds queued for cores, a landing's standalone program used to take
    /// the first grant and block the tests that also link it. Let those tests go first.
    /// Only a test command can offer a program, so the two cannot defer to each other.
    /// A build waiting for room or readers has given up its slot and has no such priority.
    fn tests_link_program(&self, flight: &Flight) -> bool {
        flight.test_programs.get().is_some_and(|programs| {
            programs
                .iter()
                .any(|(request, hash)| request == &self.request && hash == &self.hash)
                && crate::steps::class() == Some(super::Class::Land)
        })
    }

    /// A build that reserved an overlapping directory or can supply this program.
    fn ahead(&self, state: &State) -> Option<Turn> {
        state
            .flights
            .iter()
            .find_map(|(key @ (request, _), flight)| {
                (request.tree == self.request.tree
                    && !Arc::ptr_eq(flight, &self.flight)
                    && flight.overlaps(&self.flight.outputs)
                    && (!flight.stands_aside()
                        || (!state.waiting_for_room.contains(key)
                            && self.tests_link_program(flight))))
                .then(|| Turn::Build(Arc::clone(flight), request.clone()))
            })
    }

    /// Builds in this daemon can share a file lock. Check the reservation again
    /// under the state lock because a build can go first after `take_turn` succeeds.
    pub(super) fn claim_outputs(&self) -> bool {
        let mut state = lock(&self.manager.state);
        if self.flight.stands_aside() && self.ahead(&state).is_some() {
            return false;
        }
        state.waiting_for_room.remove(&self.key());
        self.flight.aside.store(false, Ordering::SeqCst);
        true
    }

    /// Checks whether the outputs are free for this build again, leaving the flight standing
    /// aside until [`Self::claim_outputs`] runs after the output locks are actually acquired.
    pub(super) fn take_turn(&self, plan: &Plan) -> Turn {
        let state = lock(&self.manager.state);
        if let Some(turn) = self.ahead(&state) {
            return turn;
        }
        if !state.outputs_free(&plan.path, &plan.product.outputs) {
            return Turn::Readers;
        }
        Turn::Ours
    }

    /// Frees the output directories, removes the flight and ends its claim on the tree volume,
    /// in `state`. Returns the build's growth to remember when `built`.
    fn release(&self, state: &mut State, built: bool) -> Option<super::growth::Sample> {
        let key = (self.request.clone(), self.hash.clone());
        if state.flights.remove(&key).is_some() {
            state.room_epoch = state.room_epoch.wrapping_add(1);
        }
        if built {
            *state
                .succeeded
                .entry(self.request.tree.clone())
                .or_default() += 1;
            for ((request, _), other) in &state.flights {
                if request.tree == self.request.tree
                    && other.stands_aside()
                    && other.overlaps(&self.flight.outputs)
                {
                    other.passed.store(true, Ordering::SeqCst);
                }
            }
        }
        state.release_room(&key, built)
    }

    /// Let callers collect a measurement without publishing its synthetic input
    /// hash, or caching an instrumentation failure as a product failure.
    pub(super) fn finish_measurement(
        mut self,
        result: &BuildResult,
        writer: Option<super::output_locks::OutputLocks>,
    ) {
        self.finished = true;
        self.release(&mut lock(&self.manager.state), false);
        drop(writer);
        self.flight.finish(result.clone());
        self.manager.ended.notify_all();
    }

    /// Ends the build with `result`. `remember` says whether a failure is one the same inputs
    /// would repeat, so that later requests get it without building. What the tree now holds is
    /// stored before any joined request is woken.
    pub(super) fn finish(self, result: &BuildResult, remember: bool) {
        self.finish_group(result, remember, None, None, None);
    }

    pub(super) fn key(&self) -> super::growth::FlightKey {
        (self.request.clone(), self.hash.clone())
    }

    pub(super) fn finish_group(
        mut self,
        result: &BuildResult,
        remember: bool,
        group: Option<super::pending::Group>,
        package_build: Option<super::coverage::PackageBuild>,
        writer: Option<super::output_locks::OutputLocks>,
    ) {
        self.finished = true;
        let mut state = lock(&self.manager.state);
        let built = matches!(result, BuildResult::Built { .. });
        if let Some(sample) = self.release(&mut state, built) {
            self.manager
                .remember_growth(&mut state, &self.request, sample);
        }
        let request = &self.request;
        if let Some(group) = group {
            group.publish(self.manager, &mut state, built);
        }
        let change = match result {
            BuildResult::Built { .. } => {
                state.failed.remove(request);
                state.hold(request.clone(), self.hash.clone());
                if let Some(build) = package_build {
                    state.recent.hold_packages(build);
                }
                Some(Change::Held)
            }
            BuildResult::Failed { output, .. } => {
                // A failed build may have rewritten part of its outputs, so the tree no longer
                // holds the last state that was built.
                state.held.remove(request);
                if remember {
                    let failure = (self.hash.clone(), output.clone());
                    state.failed.insert(request.clone(), failure);
                    Some(Change::Failed(output.clone()))
                } else {
                    Some(Change::NotHeld)
                }
            }
            BuildResult::Current => None,
        };
        if let Some(change) = change {
            self.manager.store_change(request, &self.hash, &change);
        }
        drop(state);
        // Release the output locks and holder record before waking waiters, so a woken build
        // or check does not see the finished build's lock still held.
        drop(writer);
        self.flight.finish(result.clone());
        self.manager.ended.notify_all();
    }
}

impl Drop for FlightGuard<'_> {
    fn drop(&mut self) {
        if self.finished {
            return;
        }
        self.release(&mut lock(&self.manager.state), false);
        let failed = self
            .manager
            .failure(&self.request.product, "the build stopped without a result");
        self.flight.finish(failed);
        self.manager.ended.notify_all();
    }
}

/// Whether `activity` builds products ahead of need: a tree's lease build, which builds every
/// prebuild product for the ticket that just leased it, or the idle build of a free tree. Such
/// a build is a guess. Once a command in the tree asks for a product, that command knows what
/// it needs, and the guess gives way to it.
pub(super) fn is_prebuild(activity: &Activity) -> bool {
    matches!(activity.kind(), Kind::Loop(name) if PREBUILDS.contains(&name.as_str()))
}

/// The names of the loops that build ahead of need.
pub(crate) const PREBUILDS: [&str; 2] = ["ignite-lease-prebuild", "ignite-idle-prebuild"];
