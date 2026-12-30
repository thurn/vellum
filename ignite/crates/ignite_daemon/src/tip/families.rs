//! Running a round's checks: each family's batches from one listing, several families at once.
//!
//! A family's batches are cut from every check of the family this platform lists at the tip,
//! not only those this machine still has to run, with the costs the hub fixed for the tip
//! ([`ignite_core::tipround`]). Checks the hub switched off as flaky and checks another family
//! covers are cut over too, so a check switched off partway through a round does not shift
//! the batches of a machine that listed the family after it. So every machine cuts the same
//! batches, and a batch number names the same checks on each, however many of them another
//! machine has run meanwhile. A batch is then run for the checks in it that still need a run
//! here, and one with none is not claimed.
//!
//! A train verifier can hold two nextest batches together while it builds their packages.
//! Other batches are claimed from the hub one at a time, right before each runs, so two machines
//! never run the same batch and a claim never lapses while its batch waits. While a batch runs,
//! the round claims it again every [`RENEW_EVERY`], which renews the claim, so a batch that runs
//! longer than the hub's claim (15 minutes) is not taken by another machine meanwhile. The round
//! runs in a verb process of its own (see `round`), so its claims are renewed across a restart
//! of the daemon too. Families run on up to [`TipWork::parallel`] threads in the same landing
//! tree for each phase. The build manager can share a product only within a tree. Every command
//! asks the scheduler for its cores in the `tip` class, so a busy machine runs fewer at once.
//!
//! Before a family's thread leases a tree for it, the round asks the hub which of the family's
//! checks to run here still need a run: no other machine holds their batch's claim or has
//! stored their result (`Round::left_elsewhere`). Leasing a tree for a family lists it, and
//! listing builds its products. A slow machine used to build a family for many minutes and then
//! find that faster machines had claimed every batch meanwhile, so it ran nothing. A family with
//! none left is skipped and counted as left to other machines ([`Elsewhere`]), not as unrun; it
//! stores no verdict, so a later round still runs the checks if those claims lapse. A hub that
//! cannot answer leaves the family to run, so a failed lookup never loses a check.
//!
//! The lookup alone was not enough: a family whose products took 10 to 58 minutes to build was
//! still unclaimed when it was looked up, and claimed by faster machines by the time the build
//! finished. So the family's thread also claims its first batch it can get before leasing the
//! tree, and the renewer holds that claim through the build. A family whose every batch another
//! machine already holds is not built and is counted in [`Elsewhere`] too.
//!
//! A family's products are built once per platform at a commit when one machine can run the
//! family's work. Over the week to 2026-12-09 both macOS verifiers built the client at 57% of
//! tip commits, each for the batches the other had not claimed yet, about 89 core-hours a week
//! of second builds. So a family's first claim is sole ([`TipClaim::sole`]) when the CPU
//! seconds of its checks still unclaimed fit within the tip budget: the hub refuses it while
//! another machine holds a claim on any of the family's batches at the tip, and the family is
//! left to that machine and counted in [`Elsewhere`]. A family whose unclaimed checks are more
//! than the budget, or whose checks have no recorded cost, is shared as before, and so is one
//! whose machine stops renewing its claims, once they expire.
//!
//! A required failure before `master` moves stops the round from starting other families and
//! stops their batches, but the family that failed runs its remaining batches. The checks of
//! one family read mostly the same inputs, so a landing that breaks one of them often breaks
//! many. On 2026-11-28 a landing of phone layout changes broke some 15 `client-interface`
//! checks. The round that found the first of them stopped its family at that batch, and each
//! later round confirmed the known failures and ran nothing else. The other broken checks were
//! found one or two at a time, each after the fix for the last had landed, from 03:40 to 07:50,
//! and `master` did not move for more than six hours. Finishing the failing family costs a few
//! minutes of a round that cannot promote, and its verdict and culprit search then cover every
//! check that landing broke in the family at once. While `master` is held back, a failure stops
//! no family at all (see `held`).

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use ignite_core::config::Os;
use ignite_core::ids::{CheckName, Commit, InputHash, TreeId};
use ignite_core::protocol::hub::{
    ResultKey, TipCheckFailures, TipClaim, TipClaimReply, TipUnclaimed, TipUnclaimedBatch,
};
use ignite_core::time::Timestamp;
use ignite_core::tipround::TipCosts;
use ignite_core::traits::Result;

use super::cut::{batches, by_family, family_costs};
use super::{BatchTarget, BatchTree, TipCheck, TipRun, TipVerifier, candidate};
use crate::checks::BatchCallbacks;
use crate::checks::plan::class_rates;
use crate::server::Context;

/// How often a running batch's claim is renewed: a third of the hub's claim
/// ([`ignite_store::hub::tips::CLAIM_SECONDS`]), so two renewals can fail before it lapses.
pub const RENEW_EVERY: Duration = Duration::from_secs(300);

/// How often a phase that yields to a train asks the hub, while a batch runs, whether one waits.
pub(super) const TRAIN_POLL: Duration = Duration::from_secs(60);

/// How long [`RunPhase::Owed`] runs overdue families past a newer `staging` tip before yielding
/// to it, once at least one batch has finished. Long enough for each round to make steady
/// forward progress on large overdue families (whose results are cached by content hash across
/// rounds), and short enough that an overdue family with tens of thousands of checks cannot
/// pin a verifier on an already-promoted commit and stall `master` for hours.
pub(super) const OWED_SLICE_S: f64 = 15.0 * 60.0;

/// One family's batches, in the order every machine cuts them.
pub(super) type FamilyBatches = (String, Vec<(u32, Vec<CheckName>)>);

/// The checks a round skipped, by family, because when it came to their family every one of
/// them was claimed or answered by another machine (see the module documentation).
pub(super) type Elsewhere = BTreeMap<String, Vec<CheckName>>;

/// What [`TipVerifier::run_families`] returns: the newer tip that ended the round, if one did,
/// the runs, and the checks left to other machines.
pub(super) type FamilyRuns = (Option<Commit>, Vec<TipRun>, Elsewhere);

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the verifier knows about a family's checks when it runs them.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum RunPhase {
    Train,
    Build,
    BeforeMaster,
    AfterMaster,
    /// A failed round's run of the checks past the budget that its culprit may have broken
    /// (see `sweep`). It yields between batches when the shared candidate changes or
    /// `master` advances to the tip.
    Sweep,
    /// After `master` moves, the checks of families a platform has owed for a day (see
    /// [`ignite_core::tipround::OWED_LIMIT_S`]). Like [`RunPhase::AfterMaster`], except that it
    /// ignores a newer `staging` tip until at least one batch has finished and [`OWED_SLICE_S`]
    /// has elapsed: otherwise families too expensive for the tip budget are cut short by every
    /// landing and never verified, while an unbounded run can pin a verifier for hours and
    /// stall `master`.
    Owed,
    /// In train mode, after a train promotes, the listed checks with no verdict at the shipped
    /// `master` (see `train::after`). It yields between batches once a train needs this
    /// platform, and runs its families in the order of their checks' oldest newest result.
    Deferred,
    /// The checks of a train that an exclusion conflict holds (see `train::held`). It yields as
    /// [`RunPhase::Deferred`] does and runs its families in the caller's order. Only this host
    /// verifies them, so it takes its batches without asking the hub, which grants none at a
    /// train's head without the train's lease.
    Held,
}

impl RunPhase {
    /// Whether the phase runs nothing that `master` waits for, so a failure stops no other
    /// family and nothing draws on the tip reserve.
    fn after_master(self) -> bool {
        matches!(
            self,
            Self::AfterMaster | Self::Owed | Self::Sweep | Self::Deferred | Self::Held
        )
    }

    /// Whether nothing waits for the phase, so it stops for a train that needs this machine and
    /// for a landing's replay that needs its tree.
    fn yields(self) -> bool {
        matches!(self, Self::Deferred | Self::Held)
    }
}

/// What the threads of one round share.
struct Round<'a> {
    verifier: &'a TipVerifier,
    ctx: &'a Context,
    tip: &'a Commit,
    /// Whether `master` is already at `tip`, so that the round runs only checks past the tip
    /// budget. Such a round yields to a newer `staging` tip before any family or batch, even
    /// with work under way: the next round is what moves `master` now, and the checks left
    /// over are in the next tip's set.
    after_master: bool,
    /// What the round runs its checks for. A [`RunPhase::Sweep`] runs after its required
    /// failure was reported.
    phase: RunPhase,
    /// When this phase started, used to bound [`RunPhase::Owed`] when a newer `staging` tip waits.
    started: Timestamp,
    /// Set once at least one batch or family has finished, so [`RunPhase::Owed`] always makes
    /// forward progress before yielding to a newer `staging` tip.
    owed_progressed: AtomicBool,
    /// Claim names for checks scoped to an OS or to an individual verifier.
    claim_scopes: BTreeMap<&'a str, (Os, bool)>,
    /// The result key of each check to run, which the hub looks up for a stored result.
    keys: HashMap<&'a CheckName, &'a ResultKey>,
    /// The families to run. A [`RunPhase::Deferred`] sweep queues them with no batches and cuts
    /// each family's when its turn comes (see [`Round::cut_deferred`]).
    queue: Mutex<VecDeque<FamilyBatches>>,
    to_run: &'a [&'a TipCheck],
    /// Families that require at least one exclusive (capacity-one) resource on this machine.
    exclusive: HashSet<String>,
    families: Vec<String>,
    /// Shared tree leased by the caller (e.g. a train slice overlapping rechecks with queued
    /// families), used instead of leasing a second tree.
    shared_tree: Option<&'a TreeId>,
    /// Claimed families at one commit share the lease, including when they build concurrently.
    tree: OnceLock<Result<Option<BatchTree>>>,
    /// The round's activity, used to cancel pending builds and waits when yielding to a train.
    activity: Option<Arc<crate::steps::Activity>>,
    /// Set when this round stopped its own activity to yield to a due train, so `run_workers`
    /// withdraws the own stop before `require_running`.
    own_stopped: AtomicBool,
    /// The commit that ended the round, or the error reading `staging` after promotion.
    ended: Mutex<Option<Result<Commit>>>,
    /// Set once a [`RunPhase::Deferred`] sweep has given up its landing tree to a replay (see
    /// [`Round::gives_tree_to_replay`]).
    gave_tree: AtomicBool,
    /// Set once a required check fails before `master` moves, so no worker starts another
    /// family on a tip that can no longer promote.
    failed_required: AtomicBool,
    /// The families with a required failure, which still run their remaining batches, and the
    /// stop flag of each family under way, raised for the others at the first failure.
    failing: Mutex<Failing>,
    runs: Mutex<Vec<TipRun>>,
    elsewhere: Mutex<Elsewhere>,
    /// The batch or pair each family is running, which the renewer claims again.
    held: Mutex<BTreeMap<String, (u32, Option<u32>)>>,
    /// The costs each family was cut by, which say whether one machine can run what is left.
    costs: Mutex<HashMap<String, TipCosts>>,
    /// The tip budget in CPU seconds, read from the hub's rates when first needed.
    budget_seconds: OnceLock<f64>,
}

/// What the hub said about a family's checks before the round builds it.
enum Lookup {
    /// Another machine holds or has answered every check to run here.
    Elsewhere,
    /// The checks still to run that no other machine holds.
    Left(Vec<CheckName>),
    /// The hub could not answer.
    Unknown,
}

/// Which families of a round have failed a required check, and each running family's stop flag.
#[derive(Default)]
struct Failing {
    families: HashSet<String>,
    stops: HashMap<String, Arc<AtomicBool>>,
}

impl Round<'_> {
    fn run_workers(&self, failed: &(impl Fn(&str, &[ResultKey]) + Sync)) {
        // Each family's thread works for the round's activity, so its builds run in the `tip`
        // class and `ignite status` shows which family it is on.
        let activity = self.activity.as_ref();
        let done = AtomicBool::new(false);
        let base = self.verifier.work.parallel().max(1);
        let split = self.phase == RunPhase::Train && {
            let queue = lock(&self.queue);
            let has_exclusive = queue.iter().any(|(f, _)| self.exclusive.contains(f));
            let has_independent = queue.iter().any(|(f, _)| !self.exclusive.contains(f));
            has_exclusive && has_independent
        };
        let yields = self.phase.yields();
        let canonical = yields && self.verifier.canonical_platform(self.ctx).is_some();
        // Made before any batch starts. The renewer once made it when its thread began to run, and
        // a train boundary that had passed by then went unseen until the next poll.
        let polls = super::train::TrainPollSchedule::new(self.ctx, canonical, TRAIN_POLL);
        thread::scope(|scope| {
            let mut workers = Vec::new();
            if split {
                // One lane queues exclusive-resource families in order so the waiting check
                // keeps its scheduler precedence (`kept_for_tip`) without claiming further
                // blocked families ahead of time, while independent families progress on the
                // normal worker slots until none remain.
                workers.push(scope.spawn(|| {
                    self.drain_queue(
                        activity,
                        || self.next_where(|f| self.exclusive.contains(f)),
                        failed,
                    );
                }));
                for _ in 0..base {
                    workers.push(scope.spawn(|| {
                        self.drain_queue(
                            activity,
                            || self.next_where(|f| !self.exclusive.contains(f)),
                            failed,
                        );
                    }));
                }
            } else {
                for _ in 0..base {
                    workers.push(scope.spawn(|| {
                        self.drain_queue(activity, || self.next(), failed);
                    }));
                }
            }
            let renewer = scope.spawn(|| {
                self.renew_until(&done, self.verifier.renew_every, polls);
            });
            let mut panicked = None;
            for worker in workers {
                if let Err(panic) = worker.join() {
                    panicked.get_or_insert(panic);
                }
            }
            done.store(true, Ordering::SeqCst);
            renewer.thread().unpark();
            let _ = renewer.join();
            if self.own_stopped.load(Ordering::SeqCst)
                && let Some(activity) = activity
            {
                activity.withdraw_own_stop();
            }
            if let Some(panic) = panicked {
                std::panic::resume_unwind(panic);
            }
        });
    }

    fn drain_queue(
        &self,
        activity: Option<&Arc<crate::steps::Activity>>,
        mut take: impl FnMut() -> Option<FamilyBatches>,
        failed: &(impl Fn(&str, &[ResultKey]) + Sync),
    ) {
        let _entered = activity.map(crate::steps::Activity::enter);
        while let Some((family, mut batches)) = take() {
            if self.phase == RunPhase::Deferred {
                batches = self.cut_deferred(&family);
                // Reading a large family's record takes minutes, and a train may need the
                // machine by now.
                if self.should_stop() {
                    break;
                }
            }
            let left = match self.lookup(&family, &batches) {
                Lookup::Elsewhere => continue,
                Lookup::Left(left) => Some(left),
                Lookup::Unknown => None,
            };
            crate::steps::step(format!("verifying family {family}"));
            let runs = self.run_family(&family, &batches, left.as_deref(), failed);
            if self.phase == RunPhase::BeforeMaster {
                self.verifier
                    .file_held_failures(self.ctx, self.tip, runs.iter());
            }
            lock(&self.held).remove(&family);
            if !runs.is_empty() {
                self.owed_progressed.store(true, Ordering::SeqCst);
            }
            lock(&self.runs).extend(runs);
        }
    }

    /// The batches of `family` in a sweep, the longest wait for a verdict first. The family's
    /// costs and record are read here, so that no other family waits for them.
    fn cut_deferred(&self, family: &str) -> Vec<(u32, Vec<CheckName>)> {
        let checks: Vec<&TipCheck> = self
            .to_run
            .iter()
            .copied()
            .filter(|check| check.family == family)
            .collect();
        let work = &self.verifier.work;
        let claim = work.tip_claim_seconds().get(family).copied();
        let costs = |family: &str| {
            let costs = family_costs(self.ctx, self.tip, family, claim);
            lock(&self.costs).insert(family.to_owned(), costs.clone());
            costs
        };
        let cut = batches(&self.verifier.listed, &checks, &costs, &work.single_batch());
        let numbered = cut.into_iter().map(|(_, batch, names)| (batch, names));
        let mut queued = (family.to_owned(), numbered.collect());
        self.verifier
            .sweep_batches(self.ctx, self.tip, &checks, &mut queued);
        queued.1
    }

    /// The next family to run, or `None` when none is left or the round should stop.
    fn next(&self) -> Option<FamilyBatches> {
        let next = lock(&self.queue).pop_front()?;
        (!self.should_stop()).then_some(next)
    }

    /// The next queued family matching `want`, preserving relative order, or `None` when none
    /// matches or the round should stop.
    fn next_where(&self, want: impl Fn(&str) -> bool) -> Option<FamilyBatches> {
        if self.should_stop() {
            return None;
        }
        let mut queue = lock(&self.queue);
        let index = queue.iter().position(|(family, _)| want(family))?;
        let next = queue.remove(index)?;
        (!self.should_stop()).then_some(next)
    }

    /// Records a required failure in `family`: no other family starts, and the batches of the
    /// families under way stop, except those of a family that failed itself.
    fn fail_family(&self, family: &str) {
        let mut failing = lock(&self.failing);
        failing.families.insert(family.to_owned());
        self.failed_required.store(true, Ordering::SeqCst);
        let Failing { families, stops } = &*failing;
        for (other, stop) in stops {
            if !families.contains(other) {
                stop.store(true, Ordering::SeqCst);
            }
        }
    }

    /// The flag that stops `family`'s batches, raised already when another family has failed or
    /// the round has already ended.
    fn family_stop(&self, family: &str) -> Arc<AtomicBool> {
        let mut failing = lock(&self.failing);
        let raised = (self.failed_required.load(Ordering::SeqCst)
            && !failing.families.contains(family))
            || lock(&self.ended).is_some();
        Arc::clone(
            failing
                .stops
                .entry(family.to_owned())
                .or_insert_with(|| Arc::new(AtomicBool::new(raised))),
        )
    }

    /// Raises every running family's stop flag and, in a deferred sweep, stops the round's own
    /// activity so pending builds, core waits and landing tree waits yield to the due train.
    fn stop_for_train(&self) {
        for stop in lock(&self.failing).stops.values() {
            stop.store(true, Ordering::SeqCst);
        }
        if self.phase.yields()
            && let Some(activity) = self.activity.as_ref()
            && activity.stop_itself()
        {
            self.own_stopped.store(true, Ordering::SeqCst);
        }
    }

    /// Whether `family` should start no further batch: the round should stop, unless its only
    /// reason is a failure in this family, whose remaining batches still run.
    fn should_stop_batches(&self, family: &str) -> bool {
        if self.failed_required.load(Ordering::SeqCst)
            && !lock(&self.failing).families.contains(family)
        {
            return true;
        }
        self.should_stop_except_failure() || self.gives_tree_to_replay()
    }

    /// Whether this sweep of deferred checks gives up its landing tree because a landing's
    /// replay waits for a landing tree. Nothing waits for the sweep, so it stops its builds and
    /// batches and ends, leaving the remaining checks to the next sweep once landings are clear.
    /// No other phase gives up its tree: a train waits on them.
    fn gives_tree_to_replay(&self) -> bool {
        if !self.phase.yields() {
            return false;
        }
        if self.gave_tree.load(Ordering::SeqCst) {
            return true;
        }
        let gives = self.verifier.work.replay_waits();
        if gives && !self.gave_tree.swap(true, Ordering::SeqCst) {
            eprintln!(
                "ignite: the deferred checks at {} give their landing tree to a waiting replay",
                self.tip
            );
        }
        gives
    }

    /// Before promotion, landings can keep advancing `staging` while both verifiers work
    /// on the same candidate, and a newer candidate ends the round once `master` reaches its
    /// tip, a revert replaces it, upkeep has frozen landings, or the grace window expires
    /// (see `candidate::ends_checks`).
    /// After promotion, a newer `staging` tip can use these trees.
    fn should_stop(&self) -> bool {
        self.failed_required.load(Ordering::SeqCst)
            || self.should_stop_except_failure()
            || self.gives_tree_to_replay()
    }

    /// Whether [`RunPhase::Owed`] has finished at least one batch and reached its per-round
    /// slice cap, so it may now yield to a newer `staging` tip.
    fn owed_cap_reached(&self) -> bool {
        self.owed_progressed.load(Ordering::SeqCst)
            && self.ctx.clock.now().seconds_since(self.started) >= OWED_SLICE_S
    }

    /// [`Round::should_stop`] without a required failure as a reason.
    fn should_stop_except_failure(&self) -> bool {
        if crate::steps::stop_requested()
            || self.verifier.machine_is_off()
            || lock(&self.ended).is_some()
        {
            return true;
        }
        if self.phase == RunPhase::Train {
            return self.verifier.train_lease_lost();
        }
        let ended = if self.phase == RunPhase::Owed && !self.owed_cap_reached() {
            None
        } else if self.phase.yields() {
            self.verifier.train_waiting(self.ctx).map(Ok)
        } else if self.phase == RunPhase::Sweep {
            // `master` reaches the tip only by moving from where the round found it.
            super::round::master_reached(self.ctx, self.tip)
                .filter(|master| self.verifier.master_at_start.as_ref() != Some(master))
                .or_else(|| candidate::replacement(self.ctx, self.tip))
                .map(Ok)
        } else if self.after_master {
            match self.ctx.git.tip(&self.ctx.config.repository.staging) {
                Ok(newest) if newest == *self.tip => None,
                other => Some(other),
            }
        } else {
            candidate::ends_checks(self.ctx, self.tip, &self.verifier.replacement_grace).map(Ok)
        };
        let yielded = {
            let mut state = lock(&self.ended);
            if state.is_none() {
                *state = ended;
            }
            state.is_some()
        };
        if yielded && self.phase.yields() {
            self.stop_for_train();
        }
        yielded
    }

    /// Claims and runs `family`'s batches, reporting each batch's failures to `failed`. Before
    /// `master` moves, their builds and commands may draw on the tip reserve.
    ///
    /// The first batch is claimed before the family's tree is leased, because leasing it lists
    /// the family and listing builds its products, which on a slow machine takes up to an hour.
    /// The renewer holds that claim while the products build, so faster machines cannot claim
    /// every batch meanwhile and leave this machine with nothing to run after the build. When
    /// every batch is refused, nothing is built (see [`Round::claim_first`]). `left` holds the
    /// checks no other machine held when the hub was asked, or `None` when it could not say.
    fn run_family(
        &self,
        family: &str,
        batches: &[(u32, Vec<CheckName>)],
        left: Option<&[CheckName]>,
        failed: &dyn Fn(&str, &[ResultKey]),
    ) -> Vec<TipRun> {
        let Some(first) = self.claim_first(family, batches, left) else {
            return Vec::new();
        };
        // Batches before the first granted one were refused, as `run_batches` would refuse them.
        let batches = &batches[first..];
        let granted = Mutex::new(Some(batches[0].0));
        let claim = |batch: u32| {
            // The batch claimed before the build runs under that claim, which the renewer kept,
            // unless the round should stop now that the build is done.
            if lock(&granted).take_if(|held| *held == batch).is_some() {
                if self.should_stop_batches(family) {
                    lock(&self.held).remove(family);
                    return false;
                }
                return true;
            }
            self.claim(family, batch)
        };
        let failed = |keys: &[ResultKey]| failed(family, keys);
        // A train round posts each batch's passes before it ends (see `train::partial`), those
        // whose input hash is the obligation's, as its final evidence records them.
        let train = self.verifier.train.as_ref();
        let passed = |found: &[(CheckName, InputHash)]| {
            if self.phase == RunPhase::Train
                && let Some(attempt) = train
            {
                attempt.passed(found.iter().filter_map(|(check, hash)| {
                    let key = *self.keys.get(check)?;
                    (key.hash == *hash).then(|| key.clone())
                }));
            }
        };
        let stop = self.family_stop(family);
        let pair = |batch, next| {
            if self.should_stop_batches(family) {
                return false;
            }
            // Serialize with renewal. Renewing just the first after claiming the pair
            // would tell the portable queue that the second had already finished.
            let mut held = lock(&self.held);
            if self
                .try_ask(family, batch, false, Some(next))
                .is_some_and(|r| r.granted)
            {
                held.insert(family.to_owned(), (batch, Some(next)));
                return true;
            }
            false
        };
        let callbacks = BatchCallbacks {
            claim: &claim,
            pair: (self.phase == RunPhase::Train).then_some(&pair),
            failed: &failed,
            passed: &passed,
            stop: Some(&stop),
        };
        let pre_move = !self.after_master;
        let work = &self.verifier.work;
        let tree = if let Some(tree) = self.shared_tree {
            Some(tree)
        } else {
            match self.tree.get_or_init(|| {
                work.lease_batch_tree(self.ctx, self.tip, &self.families, !self.after_master)
            }) {
                Ok(tree) => tree.as_ref().map(BatchTree::id),
                Err(error) => {
                    if lock(&self.ended).is_some() || self.gave_tree.load(Ordering::SeqCst) {
                        return Vec::new();
                    }
                    return super::work::not_run(
                        batches.iter().flat_map(|(_, names)| names),
                        error,
                    );
                }
            }
        };
        let target = BatchTarget {
            commit: self.tip,
            tree,
        };
        let (runs, _) = work.run_batches(self.ctx, target, family, batches, &callbacks, pre_move);
        runs
    }

    /// Claims the first of `batches` the hub grants and returns its index. Returns `None` when
    /// none is granted, and then records the family's checks in `elsewhere` if every batch was
    /// refused because another machine holds it, or the claim was sole and another machine
    /// already works on the family. A batch the hub could not answer for leaves the checks
    /// unrun instead, so a later round runs them.
    fn claim_first(
        &self,
        family: &str,
        batches: &[(u32, Vec<CheckName>)],
        left: Option<&[CheckName]>,
    ) -> Option<usize> {
        let sole = self.sole(family, batches, left);
        let mut all_held = true;
        // `Round::next` has just asked whether the round should stop, and the batch claimed here
        // asks again before it runs, so the round is not asked here as well.
        for (index, (batch, _)) in batches.iter().enumerate() {
            match self.try_ask(family, *batch, sole, None) {
                Some(reply) if reply.granted => {
                    lock(&self.held).insert(family.to_owned(), (*batch, None));
                    return Some(index);
                }
                Some(TipClaimReply {
                    builder: Some(builder),
                    ..
                }) => {
                    eprintln!(
                        "ignite: tip verification: {family} not built: {builder} is already \
                         on it and can run what is left within the tip budget"
                    );
                    self.leave_elsewhere(family, batches);
                    return None;
                }
                Some(_) => {}
                None => all_held = false,
            }
        }
        if all_held {
            let count = batches.len();
            eprintln!(
                "ignite: tip verification: {family} not built: other machines hold all {count} \
                 of its batches"
            );
            self.leave_elsewhere(family, batches);
        }
        None
    }

    /// Records every check of `batches` as left to other machines.
    fn leave_elsewhere(&self, family: &str, batches: &[(u32, Vec<CheckName>)]) {
        let names = batches.iter().flat_map(|(_, n)| n.iter().cloned());
        lock(&self.elsewhere)
            .entry(family.to_owned())
            .or_default()
            .extend(names);
    }

    /// Whether the round's first claim of `family` is sole: the recorded CPU seconds of the
    /// checks of `batches` that no other machine holds (`left`, or all of them when the hub
    /// could not say) fit within the tip budget, so one machine can run them and a second
    /// need not build the family's products. A family cut without recorded costs, such as one
    /// kept in a single batch, is never sole.
    fn sole(
        &self,
        family: &str,
        batches: &[(u32, Vec<CheckName>)],
        left: Option<&[CheckName]>,
    ) -> bool {
        let names: Vec<CheckName> = match left {
            Some(left) => left.to_vec(),
            None => batches
                .iter()
                .flat_map(|(_, n)| n.iter().cloned())
                .collect(),
        };
        let Some(cost) = lock(&self.costs)
            .get(family)
            .and_then(|costs| costs.total(&names))
        else {
            return false;
        };
        cost <= *self.budget_seconds.get_or_init(|| {
            // As the split converts the budget (see `split`).
            let rate = class_rates(self.ctx).tip();
            self.ctx.config.tip.budget_billions(rate) / rate
        })
    }

    /// Claims one batch from the hub. A claim the hub cannot answer is not granted, so the
    /// batch is left for a later round.
    fn claim(&self, family: &str, batch: u32) -> bool {
        // A family asks for its next batch once the last one has finished.
        lock(&self.held).remove(family);
        self.owed_progressed.store(true, Ordering::SeqCst);
        if self.should_stop_batches(family) {
            return false;
        }
        let granted = self.ask(family, batch);
        if granted {
            lock(&self.held).insert(family.to_owned(), (batch, None));
        }
        granted
    }

    /// The name the hub keeps `family`'s claims under: scoped to an OS for checks keyed to one,
    /// and to this machine as well for checks whose results belong to the verifier.
    fn claim_name(&self, family: &str) -> String {
        match self.claim_scopes.get(family) {
            Some((os, true)) => format!("{family}@{os}@{}", self.ctx.machine),
            Some((os, false)) => format!("{family}@{os}"),
            None => family.to_owned(),
        }
    }

    /// Asks the hub which checks of `batches` no other machine has claimed or answered. When
    /// none are left, this machine has nothing of `family` to run and need not build or list
    /// it, and the checks are recorded in `elsewhere`. A hub that cannot answer leaves the
    /// family to run.
    fn lookup(&self, family: &str, batches: &[(u32, Vec<CheckName>)]) -> Lookup {
        // Only one canonical host owns each train key. Its generation's
        // evidence and the exact lookup during planning decide what remains.
        if matches!(self.phase, RunPhase::Train | RunPhase::Held) {
            return Lookup::Unknown;
        }
        let ask = TipUnclaimed {
            commit: self.tip.clone(),
            family: self.claim_name(family),
            machine: self.ctx.machine.clone(),
            batches: batches
                .iter()
                .map(|(batch, names)| TipUnclaimedBatch {
                    batch: *batch,
                    checks: names
                        .iter()
                        .filter_map(|name| self.keys.get(name).map(|key| (*key).clone()))
                        .collect(),
                })
                .collect(),
        };
        match self.ctx.hub.tip_unclaimed(&ask) {
            Ok(reply) if reply.checks.is_empty() => {
                let names: Vec<CheckName> = batches.iter().flat_map(|(_, n)| n.clone()).collect();
                eprintln!(
                    "ignite: tip verification: {family} not built: other machines hold or have \
                     answered all {} of its checks to run",
                    names.len()
                );
                lock(&self.elsewhere)
                    .entry(family.to_owned())
                    .or_default()
                    .extend(names);
                Lookup::Elsewhere
            }
            Ok(reply) => Lookup::Left(reply.checks),
            Err(error) => {
                eprintln!(
                    "ignite: tip verification: building {family} without knowing whether other \
                     machines hold its checks: {error}"
                );
                Lookup::Unknown
            }
        }
    }

    /// Asks the hub for `batch` of `family`. The hub grants a batch this machine holds again,
    /// renewing its claim. A hub that cannot answer grants nothing.
    fn ask(&self, family: &str, batch: u32) -> bool {
        self.try_ask(family, batch, false, None)
            .is_some_and(|reply| reply.granted)
    }

    /// [`Round::ask`] with the hub's whole reply, or `None` when the hub cannot answer. A
    /// `sole` claim is refused while another machine holds any batch of the family.
    fn try_ask(
        &self,
        family: &str,
        batch: u32,
        sole: bool,
        next: Option<u32>,
    ) -> Option<TipClaimReply> {
        if self.phase == RunPhase::Held {
            return Some(TipClaimReply {
                granted: true,
                expires_at: None,
                builder: None,
            });
        }
        let claim = TipClaim {
            commit: self.tip.clone(),
            family: self.claim_name(family),
            batch,
            machine: self.ctx.machine.clone(),
            sole,
        };
        match self.verifier.claim_batch(self.ctx, claim, next) {
            Ok(reply) => Some(reply),
            Err(error) => {
                eprintln!(
                    "ignite: tip verification: batch {batch} of {family} not claimed: {error}"
                );
                None
            }
        }
    }

    /// Claims every running batch again each `every`, until `done`. In a phase that yields to
    /// a train, it also asks on each [`TRAIN_POLL`] and whenever a scheduled train boundary
    /// passes on a canonical host whether one needs this platform, and if so stops pending
    /// builds, waits and batches under way so a due train does not wait for them to finish.
    fn renew_until(
        &self,
        done: &AtomicBool,
        every: Duration,
        mut poll_schedule: super::train::TrainPollSchedule,
    ) {
        let nap = every.min(Duration::from_millis(100));
        let replay_poll = if cfg!(test) {
            Duration::ZERO
        } else {
            Duration::from_secs(2)
        };
        let mut last = Instant::now();
        let mut last_replay = Instant::now();
        let yields = self.phase.yields();
        while !done.load(Ordering::SeqCst) {
            // The round unparks this thread when it is done. Sleeping the nap out made every
            // round, and so every test that runs one, last at least 0.1 seconds.
            thread::park_timeout(nap);
            // The train lease's own timer records its loss (see `train::lease`). The batches
            // under way stop then, rather than run on for a generation the hub has retired.
            let lease_lost = self.phase == RunPhase::Train && self.verifier.train_lease_lost();
            if lease_lost {
                for stop in lock(&self.failing).stops.values() {
                    stop.store(true, Ordering::SeqCst);
                }
            } else if yields
                && (last_replay.elapsed() >= replay_poll && {
                    last_replay = Instant::now();
                    self.gives_tree_to_replay()
                } || poll_schedule.due(self.ctx.clock.now())
                    && self.should_stop_except_failure())
            {
                self.stop_for_train();
            }
            if last.elapsed() < every {
                continue;
            }
            last = Instant::now();
            for (family, &(batch, next)) in lock(&self.held).iter() {
                if !self
                    .try_ask(family, batch, false, next)
                    .is_some_and(|r| r.granted)
                {
                    eprintln!(
                        "ignite: tip verification: the claim on batch {batch} of {family} was \
                         not renewed; another machine may run it too"
                    );
                }
            }
        }
    }
}

impl TipVerifier {
    /// Runs `to_run`, some of the tip's checks, at `tip` and returns the runs, in batches cut
    /// over the round's listing. Before `master` moves, a replacement selected by the hub ends
    /// the round at the next family or batch only once `master` has reached the tip.
    /// After `master` moves, a newer tip ends the round at the next family or batch
    /// whatever is under way. A family whose checks other machines all hold or have answered is
    /// skipped and returned in [`Elsewhere`].
    pub(super) fn run_families(
        &self,
        ctx: &Context,
        tip: &Commit,
        to_run: &[&TipCheck],
        phase: RunPhase,
    ) -> Result<FamilyRuns> {
        self.run_families_in_tree(ctx, tip, to_run, phase, None)
    }

    /// [`TipVerifier::run_families`], reusing `shared_tree` when the caller already leased a
    /// landing tree for this slice.
    #[allow(clippy::too_many_lines)]
    pub(super) fn run_families_in_tree(
        &self,
        ctx: &Context,
        tip: &Commit,
        to_run: &[&TipCheck],
        phase: RunPhase,
        shared_tree: Option<&TreeId>,
    ) -> Result<FamilyRuns> {
        let after_master = phase.after_master();
        let cut_by = Mutex::new(HashMap::new());
        let claims = self.work.tip_claim_seconds();
        let costs = |family: &str| {
            let costs = family_costs(ctx, tip, family, claims.get(family).copied());
            lock(&cut_by).insert(family.to_owned(), costs.clone());
            costs
        };
        let mut queue = if phase == RunPhase::Deferred {
            let families = self.sweep_families(ctx, tip, to_run).into_iter();
            families.map(|family| (family, Vec::new())).collect()
        } else {
            let single = self.work.single_batch();
            by_family(batches(&self.listed, to_run, &costs, &single))
        };
        if phase == RunPhase::Train {
            self.rank_train_queue(ctx, to_run, tip, &mut queue);
        }
        if phase == RunPhase::Held {
            super::train::callers_order(&mut queue, to_run);
        } else {
            self.carried_first(&mut queue);
        }
        if phase == RunPhase::Train {
            self.publish_portable(ctx, &queue, to_run);
        }
        let families = queue.iter().map(|(family, _)| family.clone()).collect();
        let round = Round {
            verifier: self,
            ctx,
            tip,
            after_master,
            phase,
            started: ctx.clock.now(),
            owed_progressed: AtomicBool::new(false),
            claim_scopes: claim_scopes(to_run),
            keys: to_run
                .iter()
                .map(|check| (&check.check, &check.key))
                .collect(),
            queue: Mutex::new(queue.into()),
            to_run,
            exclusive: super::run_plan::exclusive_resources(ctx, &self.host, self.work.as_ref())
                .into_keys()
                .collect(),
            families,
            shared_tree,
            tree: OnceLock::new(),
            activity: crate::steps::current(),
            own_stopped: AtomicBool::new(false),
            ended: Mutex::new(None),
            gave_tree: AtomicBool::new(false),
            failed_required: AtomicBool::new(false),
            failing: Mutex::new(Failing::default()),
            runs: Mutex::new(Vec::new()),
            elsewhere: Mutex::new(BTreeMap::new()),
            held: Mutex::new(BTreeMap::new()),
            costs: cut_by,
            budget_seconds: OnceLock::new(),
        };
        // A build check may be covered by a family we have not listed yet. Only report a
        // failure early when the check is already known to be required for master.
        let possibly_covered = (phase == RunPhase::Build).then(|| self.work.covered_by());
        let required: HashSet<&ResultKey> = to_run
            .iter()
            .filter(|check| {
                !after_master
                    && !possibly_covered
                        .as_ref()
                        .is_some_and(|families| families.contains_key(&check.family))
            })
            .map(|check| &check.key)
            .collect();
        let failed = |family: &str, keys: &[ResultKey]| {
            let checks: Vec<_> = keys
                .iter()
                .filter(|key| required.contains(*key))
                .cloned()
                .collect();
            if !checks.is_empty() && self.train.is_none() {
                if phase == RunPhase::BeforeMaster {
                    self.publish_failed(ctx, tip, checks.clone());
                    // While `master` is held back, every family runs to its end (see `held`).
                    if !self.held_back && ctx.config.effective_candidate().is_none() {
                        round.fail_family(family);
                    }
                }
                observe_failures(ctx, tip, checks);
            } else if phase == RunPhase::Train {
                self.post_train_failures(ctx, checks);
            }
        };
        round.run_workers(&failed);
        super::round::require_running()?;
        self.require_machine_on()?;
        let superseded = round
            .ended
            .into_inner()
            .unwrap_or_else(PoisonError::into_inner)
            .transpose()?;
        let runs = round
            .runs
            .into_inner()
            .unwrap_or_else(PoisonError::into_inner);
        let elsewhere = round
            .elsewhere
            .into_inner()
            .unwrap_or_else(PoisonError::into_inner);
        Ok((superseded, runs, elsewhere))
    }
}

/// [`observe_failures`] for the checks of `required` whose verdict failed on its exact key.
pub(super) fn observe_failed_verdicts<'a>(
    ctx: &Context,
    tip: &Commit,
    required: impl Iterator<Item = &'a TipCheck>,
    verdicts: &HashMap<ResultKey, TipRun>,
) {
    let keys = required
        .filter_map(|check| {
            let key = verdicts.get(&check.key)?.failure_key.as_ref()?;
            (key == &check.key).then(|| key.clone())
        })
        .collect();
    observe_failures(ctx, tip, keys);
}

/// Lets newer staging compete when a required check has an exact failed result.
pub(super) fn observe_failures(ctx: &Context, tip: &Commit, checks: Vec<ResultKey>) {
    if !checks.is_empty()
        && let Err(error) = ctx.hub.tip_check_failures(&TipCheckFailures {
            commit: tip.clone(),
            checks,
        })
    {
        eprintln!("ignite: required failures at {tip} not recorded: {error}");
    }
}

/// Claim names for checks scoped to an OS or to an individual verifier.
fn claim_scopes<'a>(to_run: &[&'a TipCheck]) -> BTreeMap<&'a str, (Os, bool)> {
    to_run
        .iter()
        .filter_map(|check| {
            Some((
                check.family.as_str(),
                (check.key.platform?, check.machine_relative),
            ))
        })
        .collect()
}
