//! Tip verification: once per `staging` tip, run the regression checks the gate left out, move
//! `master` forward when they all pass, and on a failure find the landing that caused it and
//! report a regression (see "Tip verification" and "Finding the culprit" in `docs/ignite.md`).
//!
//! - The verifier needs an exact result for each required input hash and platform.
//!   A covering check can stand in for another check when it covers all its inputs.
//! - The hub coordinates batches of about a minute so machines share work.
//!   Local checks go first. Families can run concurrently (see `families`).
//! - Each round sends the hub a record of where its time went (see `meter`).
//! - Build checks run before the remaining checks, and a failing one ends the round (see
//!   `builds`).
//! - `master` moves to the tip once every check in its set has a pass on each platform it
//!   needs. A failure or an `incomplete` check holds it. A cached failure is run once here
//!   before it holds `master`, so a fault of one run, or of Ignite, heals.
//! - If the tip fails, a bounded search can move `master` to an earlier landing whose
//!   required checks already passed, or select an earlier landing to qualify (see `ancestor`).
//! - Repeatedly incomplete checks file a ticket. Their host backs off for
//!   an hour at first, doubling to a day, and lets another machine try.
//! - The hub records missing listings, unresolved inputs and refused
//!   promotions once per tip. A telemetry failure is only logged.
//! - In candidate mode the hub coalesces new landings during a round. The canonical
//!   verifiers finish independent families and search their failures together. Earlier
//!   prefixes require exact cached passes, even for checks that the failed tip passed.
//! - In continuous mode a failed or blocked tip can give way to a newer one after a
//!   grace period. A search already under way can continue until a repair lands.
//! - With `[revert] broken_build` set, a failing build check whose search ends at one landing
//!   can revert that landing. With `[revert] stall_minutes` set, a required non-build failure
//!   can also revert a landing if `master` is stalled (see `revert`).
//! - Missing platforms wait up to [`MACHINE_WAIT_S`] before the hub files a ticket.
//!   The hub hears immediately if no machine can run a required family.

mod admission;
mod exceptions;
use exceptions::settle_runs;
mod ancestor;
mod batch;
mod bisect;
mod builds;
mod cache;
mod candidate;
mod coverage;
mod covered;
mod culprit;
mod cut;
mod decisions;
mod discovery;
pub use discovery::{FamilyFilter, ListingPhase, Narrowed};
mod defer;
mod dependents;
mod families;
mod held;
mod held_filing;
mod machines;
mod meter;
mod phases;
mod promotion;
mod replayed;
mod report;
mod restore;
mod revert;
mod round;
mod run_plan;
mod split;
mod state;
mod sweep;
pub(crate) mod train;
mod verify;
mod waiver;
mod work;

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::sync::Arc;

use ignite_core::config::Os;
use ignite_core::ids::{CheckName, Commit, Seq, TicketId, TreeId};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{IncompleteReason, ResultKey};
use ignite_core::time::Timestamp;
use ignite_core::tipround::CulpritSearch;
use ignite_core::traits::Result;

use crate::checks::{InputList, Scoring};
use crate::server::Context;

pub(crate) use bisect::{CulpritHint, Fresh, bisect_with_hint, test_suspect};
#[cfg(test)]
pub(crate) use candidate::CHECKING_GRACE_S;
pub(crate) use culprit::with_culprit;
pub use round::{ROUND_VERB, TipLoop, TipRoundVerb};
pub use work::{BatchTree, CheckTipWork, CopyGates, RoundTree, TreeWait, ticketed_landings};

/// The most runs one culprit search may make before it reports a range.
pub const MAX_RUNS: u32 = 10;

/// How long tips may wait for checks only another platform's machines can run before the hub
/// files a ticket naming those machines.
pub const MACHINE_WAIT_S: f64 = 3_600.0;

/// How long a tip that is waiting is left before it is verified again, unless a newer tip
/// arrives. Each round lists every family, and the feed changes every minute or two, so a tip
/// held by incomplete checks was listed again and again for nothing.
pub const WAITING_RETRY_S: f64 = 600.0;

/// How many lines of a failure's output a regression report carries.
const OUTPUT_LINES: usize = 40;

/// The candidate's classification of a regression check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TipCheckKind {
    Build,
    Witness,
    Other,
}

/// One regression check that a tip needs a pass for, on one platform.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TipCheck {
    pub check: CheckName,
    pub family: String,
    /// The result cache key at the commit it was listed at.
    pub key: ResultKey,
    /// The paths its input hash covers, relative to the repository.
    pub inputs: InputList<String>,
    /// False for a key on another platform, which only another machine can pass.
    pub runnable: bool,
    /// False when the hub no longer trusts the check's cached results, so it runs every time.
    pub reuse: bool,
    /// The check's calibration and results belong to the verifier that listed it.
    pub machine_relative: bool,
    /// Whether the candidate marks this family as a build family.
    pub kind: TipCheckKind,
}

impl TipCheck {
    pub(crate) fn witness(&self) -> bool {
        self.kind == TipCheckKind::Witness
    }

    pub(crate) fn is_build(&self) -> bool {
        self.kind == TipCheckKind::Build
    }
}

/// One check's outcome from a run at one commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TipRun {
    pub advisory: Option<ignite_core::tipround::shared::Harness>,
    pub check: CheckName,
    /// The hash verified for a train check, build or calibration-dependent check.
    pub input_hash: Option<ignite_core::ids::InputHash>,
    /// The exact key of a failure the cache or runner verified.
    pub failure_key: Option<ResultKey>,
    pub outcome: Outcome,
    /// The file or reference that holds a failure's output.
    pub output: Option<String>,
    /// Why an `Incomplete` check has no verdict, when the command's own run left it so. `None`
    /// when the fault was not the check's: no landing tree was free, for one.
    pub reason: Option<IncompleteReason>,
    /// The product whose failed build kept the check from running. The round reports the build
    /// once, not each of its checks.
    pub build: Option<String>,
}

/// The runs of `runs` that passed, with the input hash each passed at.
pub(crate) fn passes(runs: &[TipRun]) -> Vec<(CheckName, ignite_core::ids::InputHash)> {
    runs.iter()
        .filter(|run| run.outcome == Outcome::Pass)
        .filter_map(|run| Some((run.check.clone(), run.input_hash.clone()?)))
        .collect()
}

/// A regression check or family that tip verification cannot list or key on this machine. The
/// tip waits for it, and the hub is told once unless the machine could never run it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unlisted {
    /// The check that cannot be keyed, or `<family>:listing` for a whole family.
    pub name: CheckName,
    pub family: String,
    /// What went wrong, for the report.
    pub message: String,
    /// False for a family this machine does not run: its machine's trouble is not a fault of the
    /// repository, so a machine that can run it moves `master` instead of a ticket.
    pub reportable: bool,
    /// The required platforms when a family must pass separately on each of them.
    pub platforms: Vec<Os>,
}

/// What a tip needs: the keyed checks, and what could not be listed or keyed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TipSet {
    /// Explicit deferrals from the candidate's check manifests, including unlisted families.
    pub defer_platforms: BTreeMap<String, Vec<Os>>,
    pub checks: Vec<TipCheck>,
    pub unlisted: Vec<Unlisted>,
    /// Families whose listing command produced the same failure twice.
    pub repeated_listings: HashSet<String>,
    /// Switched-off local checks and foreign builds that may need a fresh repair pass. The tip
    /// needs none of them, but batches are cut over them too: the hub can switch a check off
    /// partway through a round, and a machine that listed the family after that must still
    /// cut the same batches as one that listed it before.
    pub off: Vec<TipCheck>,
    /// Checks listed by each family whose authoritative listing succeeded with no broken check
    /// inputs and readable check states, including checks that are switched off or non-runnable.
    pub authoritative_listings: BTreeMap<String, std::collections::BTreeSet<CheckName>>,
    /// Every family the candidate's manifests declare (see `CheckSettings::declared`).
    pub declared_families: std::collections::BTreeSet<String>,
    /// Families listed only for the files edited since their last whole listing, or not at all.
    /// Nothing is known here of their other checks.
    pub partial: BTreeSet<String>,
    /// Train witnesses that a complete local listing of their family no longer names.
    pub dropped_witnesses: Vec<CheckName>,
}

/// A check that batches are cut over: every check this machine can run that the family
/// listed at the tip, whether the tip needs it or not.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Listed {
    family: String,
    check: CheckName,
    /// The check passes on any platform, so its family is not one only this platform runs.
    portable: bool,
}

/// One landing: one ticket's commits, oldest first, and the paths they changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TipLanding {
    /// The ticket that landed it, when known.
    pub ticket: Option<TicketId>,
    pub commits: Vec<Commit>,
    pub paths: Vec<String>,
    /// The base its gate passed on, when it was pushed replayed onto a newer tip (see
    /// `LandedWork::gated_base`).
    pub gated_base: Option<Commit>,
}

impl TipLanding {
    fn last(&self) -> Option<&Commit> {
        self.commits.last()
    }
}

/// An ancestor's kept listings and the coverage declared by its manifests.
pub struct CachedTipSet {
    pub listing: TipSet,
    pub covered_by: BTreeMap<String, String>,
}

/// The commit for a family's batches and the tree shared by the phase, when leased.
#[derive(Clone, Copy)]
pub struct BatchTarget<'a> {
    pub commit: &'a Commit,
    pub tree: Option<&'a TreeId>,
}

/// What tip verification needs beyond [`Context`]: the checks at a commit, a way to run them
/// there and the landings between two commits. [`CheckTipWork`] is the real one.
pub trait TipWork: Send + Sync {
    /// The commits on staging after master, oldest first.
    fn candidate_history(
        &self,
        ctx: &Context,
        master: &Commit,
        staging: &Commit,
    ) -> Result<Vec<Commit>> {
        Ok(self
            .landings(ctx, master, staging)?
            .into_iter()
            .flat_map(|landing| landing.commits)
            .collect())
    }
    /// The regression checks of `phase` at `commit`, as this machine can list them.
    fn checks(&self, ctx: &Context, commit: &Commit, phase: ListingPhase) -> Result<TipSet>;
    #[allow(clippy::too_many_arguments)]
    fn candidate_checks(
        &self,
        ctx: &Context,
        commit: &Commit,
        phase: ListingPhase,
        _witnesses: &BTreeSet<CheckName>,
        _off_platforms: &BTreeSet<ignite_core::config::Os>,
        _filter: FamilyFilter<'_>,
        _urgent: bool,
    ) -> Result<TipSet> {
        self.checks(ctx, commit, phase)
    }
    /// [`TipWork::candidate_checks`] in `target.tree`, when the caller has leased one and other
    /// work runs in it at the same time.
    fn candidate_checks_at(
        &self,
        ctx: &Context,
        target: BatchTarget<'_>,
        phase: ListingPhase,
        witnesses: &BTreeSet<CheckName>,
        off_platforms: &BTreeSet<ignite_core::config::Os>,
        filter: FamilyFilter<'_>,
    ) -> Result<TipSet> {
        self.candidate_checks(
            ctx,
            target.commit,
            phase,
            witnesses,
            off_platforms,
            filter,
            true,
        )
    }
    /// Reads the hub's records that [`TipWork::scoring`] will ask for over the same commits, so
    /// that a round reads them while it lists and not after.
    fn read_records(&self, _ctx: &Context, _from: &Commit, _target: BatchTarget<'_>) {}
    /// Families that may contain a check whose own file changed between `from` and `to`.
    fn edited_families(&self, _ctx: &Context, _from: &Commit, _to: &Commit) -> BTreeSet<String> {
        BTreeSet::new()
    }
    /// Which of `checks` a commit after `from`, up to `to`, edits the own file of, or `None` when
    /// the changed paths cannot be read.
    fn edited_checks(
        &self,
        _ctx: &Context,
        _from: &Commit,
        _to: &Commit,
        _checks: &[TipCheck],
    ) -> Option<HashSet<CheckName>> {
        Some(HashSet::new())
    }
    /// The families whose whole listing is costly and that can be listed for some files alone.
    fn costly_listings(&self) -> BTreeSet<String> {
        BTreeSet::new()
    }
    /// When this machine last kept a whole listing of `family`, whichever round made it.
    fn listed_whole_at(&self, _family: &str) -> Option<Timestamp> {
        None
    }
    /// Every path the commits after `from`, up to `to`, changed.
    fn changed_paths(&self, _ctx: &Context, _from: &Commit, _to: &Commit) -> Result<Vec<String>> {
        Ok(Vec::new())
    }
    /// The families whose `stage` leaves their checks to the sweep after `master` moves.
    fn after_master_families(&self) -> BTreeSet<String> {
        BTreeSet::new()
    }
    /// Keys the checks at `commit` using only listings already in the cache.
    fn cached_checks(&self, _ctx: &Context, _commit: &Commit) -> Result<Option<CachedTipSet>> {
        Ok(None)
    }
    /// Runs the named checks at `commit` in a landing tree, in the `tip` class, storing their
    /// results. `rerun` ignores cached results. `pre_move` says the round runs them before
    /// `master` moves, or that the tip loop waits for them (a culprit search, a revert), so
    /// their builds and commands may draw on the tip reserve (`Reserve::TipRound`).
    fn run(
        &self,
        ctx: &Context,
        commit: &Commit,
        checks: &[CheckName],
        rerun: bool,
        pre_move: bool,
    ) -> Vec<TipRun>;
    /// Runs `checks` as [`TipWork::run`] does with `pre_move`, for a search that runs beside
    /// another one of the same round. It never takes the machine's last free landing tree, and
    /// may run at the commit where the other search runs.
    fn run_beside(
        &self,
        ctx: &Context,
        commit: &Commit,
        checks: &[CheckName],
        rerun: bool,
    ) -> Vec<TipRun> {
        self.run(ctx, commit, checks, rerun, true)
    }
    /// Like [`TipWork::run`], reusing `target.tree` when one is already leased for this slice.
    fn run_at(
        &self,
        ctx: &Context,
        target: BatchTarget<'_>,
        checks: &[CheckName],
        rerun: bool,
        pre_move: bool,
    ) -> Vec<TipRun> {
        self.run(ctx, target.commit, checks, rerun, pre_move)
    }
    /// Gates `commit` in a landing tree. Calls `leased` when it has the tree, so that a caller can
    /// tell the wait for one from the gate.
    fn staging_gate(
        &self,
        _ctx: &Context,
        _commit: &Commit,
        _leased: &dyn Fn(),
    ) -> Result<Option<Vec<CheckName>>> {
        Ok(None)
    }
    /// Runs the gate that [`TipWork::staging_gate`] runs for one of several gates of the same
    /// copy, which changes the files `changed`. It judges again only what the commits landed
    /// since the last gate in `earlier` that passed can change, in the tree which that gate used.
    fn copy_gate(
        &self,
        ctx: &Context,
        commit: &Commit,
        _changed: &[String],
        _earlier: &mut CopyGates,
    ) -> Result<Option<Vec<CheckName>>> {
        self.staging_gate(ctx, commit, &|| ())
    }
    /// Starts a round at `commit`: the first landing tree its work leases there stays leased
    /// to the round until [`TipWork::end_round`], and later work at `commit` runs in it.
    fn begin_round(&self, _commit: &Commit) {}
    /// Ends the round [`TipWork::begin_round`] started, freeing the tree it kept.
    fn end_round(&self) {}
    /// Leases a tree for the phase's families after the first batch has a claim. When `urgent`
    /// is false (background sweeps after `master` moves), never takes the machine's last free
    /// landing tree or registers as a priority waiter.
    fn lease_batch_tree(
        &self,
        _ctx: &Context,
        _commit: &Commit,
        _families: &[String],
        _urgent: bool,
    ) -> Result<Option<BatchTree>> {
        Ok(None)
    }
    /// Runs one family's batches at `target`, listing the family once. Claims each batch
    /// before it runs and reports its failures as soon as it finishes. `pre_move` is as for
    /// [`TipWork::run`].
    fn run_batches(
        &self,
        ctx: &Context,
        target: BatchTarget<'_>,
        family: &str,
        batches: &[(u32, Vec<CheckName>)],
        callbacks: &crate::checks::BatchCallbacks<'_>,
        pre_move: bool,
    ) -> (Vec<TipRun>, usize) {
        let _ = family;
        let mut runs = Vec::new();
        let mut ran = 0;
        for (batch, names) in batches {
            if (callbacks.claim)(*batch) {
                ran += 1;
                let batch_runs = self.run(ctx, target.commit, names, false, pre_move);
                (callbacks.passed)(&passes(&batch_runs));
                runs.extend(batch_runs);
            }
        }
        (runs, ran)
    }
    /// Whether a landing's replay waits for a landing tree, which a sweep of deferred checks
    /// asks before each batch.
    fn replay_waits(&self) -> bool {
        false
    }
    /// How many families a round may run at once.
    fn parallel(&self) -> usize {
        1
    }
    /// Each family's `covered_by`: the family whose checks stand for its checks of the same
    /// name.
    fn covered_by(&self) -> BTreeMap<String, String> {
        BTreeMap::new()
    }
    /// Families declared `single_batch = true`, whose tip checks run in one claimable batch.
    fn single_batch(&self) -> BTreeSet<String> {
        BTreeSet::new()
    }
    /// Each family's `tip_claim_seconds`, which replaces `tip.claim_seconds` in cutting its
    /// batches.
    fn tip_claim_seconds(&self) -> BTreeMap<String, f64> {
        BTreeMap::new()
    }
    /// Seconds the work has spent waiting for a landing tree since the last call, summed over
    /// the families that waited at once.
    fn take_tree_wait_s(&self) -> f64 {
        0.0
    }
    /// Each family's cost budget, for the families whose manifest declares one.
    fn family_budgets(&self) -> BTreeMap<String, ignite_core::family_budget::FamilyBudget> {
        BTreeMap::new()
    }
    /// The families of kind exploration, which search for new bugs and verify no commit. A
    /// listing of regression checks has none of their checks.
    fn exploration_families(&self) -> BTreeSet<String> {
        BTreeSet::new()
    }
    /// Named shared resources each family requires when running its checks.
    fn family_resources(&self) -> BTreeMap<String, Vec<String>> {
        BTreeMap::new()
    }
    /// The landings after `from` up to and including `to`, oldest first.
    fn landings(&self, ctx: &Context, from: &Commit, to: &Commit) -> Result<Vec<TipLanding>>;
    /// Whether the hub runs each of `family`'s checks, switched them off, or no longer reuses
    /// their results. A settled failed tip is due again once each of its failed checks passes
    /// or is switched off. The default knows of no check, so nothing counts as switched off.
    fn check_states(
        &self,
        _ctx: &Context,
        _family: &str,
    ) -> Result<HashMap<CheckName, ignite_core::protocol::hub::CheckState>> {
        Ok(HashMap::new())
    }
    /// Checks with a recorded product-defect catch outside `[rules] budgets`. Non-build failures
    /// can revert a landing only for `[rules] protected` checks and checks in this set.
    fn proven_checks(&self, _rules: &ignite_core::config::Rules) -> BTreeSet<CheckName> {
        BTreeSet::new()
    }
    /// What `checks` at `to` are scored by for the tip budget, with the landings since `from`;
    /// `None` when it cannot be known, and then every check runs before `master` moves.
    fn scoring(
        &self,
        ctx: &Context,
        from: &Commit,
        to: &Commit,
        checks: &[&TipCheck],
    ) -> Option<Scoring> {
        let _ = (ctx, from, to, checks);
        None
    }
}

/// How one tip's verification ended. A tip round's verb process answers with it (see `round`).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum TipOutcome {
    /// The required checks passed and `master` is at the tip.
    Verified,
    /// This host finished its train obligations. Promotion is a separate operation.
    TrainChecked,
    /// Master moved while platforms with no enabled machine still needed checks.
    VerifiedWithDeferrals {
        checks: BTreeMap<Os, Vec<CheckName>>,
    },
    /// These checks have no result yet: another machine holds their batch, only another
    /// platform can run them, or their run was incomplete. `master` waits.
    Waiting {
        checks: Vec<CheckName>,
        /// One line for each platform and family the tip waits on that no machine declared in
        /// `ignite.toml` can run there, so it would wait forever. Empty when every waited check
        /// has a machine.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        unrunnable: Vec<String>,
    },
    /// These checks failed at the tip. The round may have promoted an earlier commit.
    Failed {
        checks: Vec<CheckName>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        promoted: Option<Commit>,
    },
    /// All failures of a reporting round now have cached passes. Verify the tip again.
    Recovered,
    /// A newer tip arrived during the round; the next round verifies it.
    Superseded { by: Commit },
    /// In train mode, the sweep at the shipped `master` ran the checks without a verdict there
    /// that it could claim, and these failed (see `train::after`). Or a round ran checks of a
    /// held train into the results cache (see `train::held`). `master` and every train are
    /// untouched.
    Swept { ran: u32, failed: Vec<CheckName> },
}

/// Where a culprit search ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Culprit {
    /// The landings that may have caused the failure: one when the search finished, several
    /// when it ended early with a range.
    pub suspects: Vec<TipLanding>,
    /// The last commit of the last suspect, where the check is known to fail.
    pub first_bad: Commit,
    /// The newest commit known to pass: the one before the first suspect.
    pub last_good: Commit,
    /// How many times the check ran during the search.
    pub runs: u32,
    /// How the search ended, which the regression ticket states.
    pub search: CulpritSearch,
    /// Why the check was not confirmed to pass at `last_good`, when the search blamed the
    /// oldest landing of a range that no landing explains and the run there said nothing.
    pub unconfirmed: Option<String>,
}

/// Verifies tips one round at a time. The daemon calls [`TipVerifier::round`] in a loop.
pub struct TipVerifier {
    work: Arc<dyn TipWork>,
    clocks: Option<meter::Clocks>,
    /// The Ignite commit that records name.
    ignite: String,
    /// This machine's hostname, which the hub's tickets about its checks name. Empty when not
    /// set, and then the machine's ID stands in for it.
    host: String,
    /// The feed position already seen.
    since: Seq,
    /// The last tip that was verified or failed. A waiting or superseded tip is tried again.
    settled: Option<Commit>,
    /// The exact keys that held the last failed tip, also saved before culprit searches.
    failed: Option<state::FailedTip>,
    /// Published only while the candidate is probing historical commits.
    search: Option<round::CandidateSearch>,
    /// Held while a train's search reads the verdicts stored for a commit. Two lanes of one
    /// search that read the same commit at once would share one lease of a landing tree, and the
    /// first to finish would free the tree under the other.
    reading_stored: std::sync::Mutex<()>,
    /// The round running its own checks at a candidate before `master` moves, saved so the tip
    /// loop gives it a bounded grace window when a newer candidate appears (see `round::checking`).
    checking: Option<state::RoundAt>,
    /// The grace deadline for the replacement this round saw at a family or batch boundary.
    replacement_grace: std::sync::Mutex<Option<candidate::ReplacementGrace>>,
    /// The check states last read from the hub for each family of a settled tip's failures,
    /// with when they were read. [`TipVerifier::due`] runs on every turn of the tip loop, and
    /// a family such as client-interface has about 28,000 checks, so they are read again only
    /// after [`cache::CHECK_STATES_TTL_S`].
    check_states: std::sync::Mutex<cache::CheckStates>,
    /// Whether the last run of families gave its landing tree to a landing's waiting replay.
    gave_tree: std::sync::atomic::AtomicBool,
    /// When a failed tip gets one more round to consider a revert after a master stall.
    retry_for_stall: Option<(Commit, Timestamp)>,
    /// Policy under which the last round started. An operator may make the same tip runnable.
    fleet_version: Option<u64>,
    train: Option<train::Attempt>,
    /// The lease of a running train recovery. Each probe it makes checks the lease first.
    recovery: Option<Arc<train::Claim>>,
    train_conflicts: Option<train::ConflictStreak>,
    copy_overruns: Option<train::CopyOverruns>,
    /// The failures of a verifying train this machine has searched as a helper.
    searched: Option<train::Searched>,
    /// Backoff after a zero-run, zero-verdict train round on an unchanged head and repair state.
    train_idle: Option<train::IdleBackoff>,
    /// The train that a sweep of deferred checks last found waiting, and what it needed.
    yielded: std::sync::Mutex<Option<ignite_core::tipround::Yielded>>,
    /// The wall time of the current train generation's rounds on this platform.
    train_spent: Option<train::Spent>,
    /// The hold of a train during which this verifier has nothing left to run at its head.
    held_checks: Option<train::HeldChecks>,
    /// The last `master` at which this verifier ran every deferred check to the end (see
    /// `train::after`). No sweep runs there again, and the next one searches from it.
    swept: Option<Commit>,
    /// When each costly family was last listed whole for a sweep.
    whole: train::WholeListings,
    /// The newest tip at which this verifier saw every build check pass (see `builds`). Each
    /// poll tells the hub, which cuts a candidate early once it follows a commit that did not
    /// compile.
    built: Option<Commit>,
    attempt: Option<u64>,
    waivers: waiver::Waivers,
    exceptions: exceptions::Exceptions,
    displaced_catches: BTreeSet<CheckName>,
    /// Where master was at the start of the most recent round.
    master_at_start: Option<Commit>,
    /// Failures already reported, so a cached failure that stands for later tips is reported
    /// once.
    reported: HashSet<ResultKey>,
    /// When the tips since the last verified commit first waited on each other platform. The
    /// wait spans tips, because on a busy day a new tip arrives well within the hour.
    waiting_since: BTreeMap<Os, Timestamp>,
    /// The tips and platforms already reported as waiting.
    flagged: HashSet<(Commit, Os)>,
    /// The output references that runs on this machine returned in this round. Only these are
    /// opened to quote a failure's last lines.
    own_outputs: HashSet<String>,
    /// The checks this round cuts its batches over (see [`Listed`]).
    listed: Vec<Listed>,
    /// When this machine may run a check that gave up again, by its key: an hour after the first
    /// time, then twice as long each time, up to a day.
    held_off: HashMap<ResultKey, Timestamp>,
    /// How many runs of each check ended incomplete, which sets how long it is held off.
    incomplete_runs: HashMap<ResultKey, u32>,
    /// The incomplete checks the hub was told of.
    reported_incomplete: HashSet<ResultKey>,
    /// The tips and names (a family that could not be listed, a check without inputs, a refused
    /// push) the hub was told of.
    reported_stuck: HashSet<(Commit, CheckName)>,
    /// The cached failures run again here once, so that they stand afterwards.
    rechecked: HashSet<(Commit, ResultKey)>,
    /// The checks the last failed round selected to run before `master` moves and never ran.
    /// The next round runs them before `master` moves whatever its budget (see `split`), so a
    /// failure among them is not left for a later round that might score them out.
    carried: HashSet<CheckName>,
    /// Whether `master` was held back when this round started (see `held`): a failure then
    /// stops none of the round's families.
    held_back: bool,
    /// The failures this round files as soon as it sees them while `master` is held back.
    held_filing: held_filing::HeldFiling,
    /// A tip whose last round ended waiting, and when it may be verified again.
    resting: Option<(Commit, Timestamp)>,
    /// Where the memory above is saved between rounds (see `state`); `None` keeps it in
    /// memory only.
    saved: Option<state::Saved>,
    /// How often a running batch's claim is renewed (see `families`).
    renew_every: std::time::Duration,
    /// The commits of each landing this round reverted, and the commit that undid them (see
    /// `revert`).
    reverted: Vec<(Vec<Commit>, Commit)>,
    /// The build checks this machine can run that the round listed at its tip and that did not
    /// fail there. A revert is pushed only once those whose inputs it changes pass at it (see
    /// `dependents`).
    round_builds: Vec<TipCheck>,
    /// The available input paths of the configured revert preflight checks, including checks
    /// switched off for ordinary tip rounds.
    round_preflight: Vec<TipCheck>,
    /// Reverts pushed that the hub has not taken yet.
    unsent_reverts: Vec<ignite_core::protocol::hub::Reverted>,
    /// How the round waits for a lease another holder has.
    pause: revert::Pause,
}

impl TipVerifier {
    pub fn new(work: Arc<dyn TipWork>, ignite: impl Into<String>) -> Self {
        Self {
            work,
            clocks: None,
            ignite: ignite.into(),
            host: String::new(),
            since: Seq(0),
            settled: None,
            failed: None,
            search: None,
            reading_stored: std::sync::Mutex::default(),
            checking: None,
            replacement_grace: std::sync::Mutex::new(None),
            check_states: std::sync::Mutex::default(),
            gave_tree: std::sync::atomic::AtomicBool::new(false),
            retry_for_stall: None,
            fleet_version: None,
            train: None,
            recovery: None,
            train_conflicts: None,
            copy_overruns: None,
            searched: None,
            train_idle: None,
            yielded: std::sync::Mutex::default(),
            train_spent: None,
            held_checks: None,
            swept: None,
            whole: train::WholeListings::default(),
            built: None,
            attempt: None,
            waivers: waiver::Waivers::default(),
            exceptions: exceptions::Exceptions::default(),
            displaced_catches: BTreeSet::new(),
            master_at_start: None,
            reported: HashSet::new(),
            waiting_since: BTreeMap::new(),
            flagged: HashSet::new(),
            own_outputs: HashSet::new(),
            listed: Vec::new(),
            held_off: HashMap::new(),
            incomplete_runs: HashMap::new(),
            reported_incomplete: HashSet::new(),
            reported_stuck: HashSet::new(),
            rechecked: HashSet::new(),
            carried: HashSet::new(),
            held_back: false,
            held_filing: held_filing::HeldFiling::default(),
            resting: None,
            saved: None,
            renew_every: families::RENEW_EVERY,
            reverted: Vec::new(),
            round_builds: Vec::new(),
            round_preflight: Vec::new(),
            unsent_reverts: Vec::new(),
            pause: revert::sleep(),
        }
    }

    /// Renews the claims of running batches every `every` instead of every
    /// [`families::RENEW_EVERY`], as tests do.
    #[must_use]
    pub fn renewing_claims_every(mut self, every: std::time::Duration) -> Self {
        self.renew_every = every;
        self
    }

    /// Names this machine's hostname in the reports of checks that stay incomplete, so the
    /// hub's tickets say `jarvis` rather than the machine's ID.
    #[must_use]
    pub fn with_host(mut self, host: impl Into<String>) -> Self {
        self.host = host.into();
        self
    }

    /// Waits up to `wait_s` for the hub's feed to show a change, then verifies the shared
    /// candidate if it is due. Returns the candidate and how it ended, or `None` when there was
    /// nothing to verify. The daemon splits this in two: its tip loop waits on the feed and
    /// selects the target, and a verb process runs
    /// [`TipVerifier::round_at`] (see `round`).
    pub fn round(&mut self, ctx: &Context, wait_s: u32) -> Result<Option<(Commit, TipOutcome)>> {
        let batch = ctx.hub.feed(self.since, wait_s)?;
        self.since = self.since.max(batch.seq);
        let Some(selected) = self.next_candidate(ctx)? else {
            return Ok(None);
        };
        let outcome = self.round_selected(ctx, &selected, self.since)?;
        Ok(Some((selected.commit, outcome)))
    }

    /// The feed position already seen.
    pub fn since(&self) -> Seq {
        self.since
    }

    /// Whether `tip` needs a round. A settled failure is due again once the hub has a pass for
    /// each of its failed keys or has switched that check off, or when a required failure
    /// qualifies for stall reverts.
    pub fn due(&self, ctx: &Context, tip: &Commit) -> bool {
        let notice = self.fleet_notice();
        if notice
            .as_ref()
            .is_some_and(|notice| notice.state == ignite_core::fleet::MachineState::Off)
        {
            return false;
        }
        if self.fleet_version != notice.map(|notice| notice.version) {
            return true;
        }
        let settled = self.settled.as_ref() == Some(tip);
        let resting = matches!(&self.resting, Some((resting, until)) if resting == tip && ctx.clock.now() < *until);
        if (settled || resting) && self.needs_catch_up(ctx, tip) {
            return true;
        }
        if settled {
            return (ctx.config.revert.stall_minutes.is_some()
                && self
                    .retry_for_stall
                    .as_ref()
                    .is_some_and(|(failed, at)| failed == tip && ctx.clock.now() >= *at))
                || self.failure_recovered(ctx, tip, None);
        }
        !resting
    }

    fn needs_catch_up(&self, ctx: &Context, tip: &Commit) -> bool {
        self.master_at_start.as_ref() != Some(tip)
            && self.local_platform(ctx).is_some_and(|platform| {
                ctx.hub.tip_coverage().is_ok_and(|coverage| {
                    coverage
                        .platforms
                        .get(&platform)
                        .is_some_and(|state| state.deferred.is_some())
                }) && ctx
                    .git
                    .tip(&ctx.config.repository.master)
                    .is_ok_and(|master| master == *tip)
            })
    }

    /// One round: verifies `tip`, remembers whether it settled or rests, and saves the memory
    /// with the feed position `since` the round was started at.
    pub fn round_at(&mut self, ctx: &Context, tip: &Commit, since: Seq) -> Result<TipOutcome> {
        self.round_selected(ctx, &self.select_tip(ctx, tip)?, since)
    }

    fn round_selected(
        &mut self,
        ctx: &Context,
        selected: &candidate::Selected,
        since: Seq,
    ) -> Result<TipOutcome> {
        let tip = &selected.commit;
        self.since = self.since.max(since);
        let now = ctx.clock.now();
        let fleet_version = self.fleet_notice().map(|notice| notice.version);
        let outcome = self.verify_selected(ctx, selected)?;
        self.fleet_version = fleet_version;
        if self.settled.as_ref() == Some(tip) {
            self.settled = None;
        }
        self.resting = None;
        match &outcome {
            TipOutcome::Verified
            | TipOutcome::VerifiedWithDeferrals { .. }
            | TipOutcome::Failed { .. } => {
                self.settled = Some(tip.clone());
            }
            // The train hub schedules retries: a local timer keyed by SHA hides a new generation.
            TipOutcome::Waiting { checks, .. } if let Some(pin) = &selected.pin => {
                train::log_waiting(pin, checks);
            }
            TipOutcome::Waiting { checks, unrunnable } => {
                eprintln!(
                    "ignite: tip {tip} waits for {} checks ({}); trying again in {} minutes",
                    checks.len(),
                    machines::waiting_summary(checks),
                    WAITING_RETRY_S / 60.0
                );
                for line in unrunnable {
                    eprintln!("ignite: tip {tip} can never verify: {line}");
                }
                self.resting = Some((tip.clone(), now.plus_seconds(WAITING_RETRY_S)));
            }
            TipOutcome::TrainChecked
            | TipOutcome::Recovered
            | TipOutcome::Superseded { .. }
            | TipOutcome::Swept { .. } => {}
        }
        self.save(ctx);
        Ok(outcome)
    }
}

fn verdict(check: &TipCheck, outcome: Outcome, output: Option<String>) -> TipRun {
    TipRun {
        check: check.check.clone(),
        input_hash: (check.is_build() || check.machine_relative).then(|| check.key.hash.clone()),
        advisory: None,
        failure_key: (outcome == Outcome::Fail).then(|| check.key.clone()),
        outcome,
        output,
        reason: None,
        build: None,
    }
}

/// Whether any changed path is one of `inputs` or lies inside one of them.
fn touches<'a>(changed: &[String], inputs: impl IntoIterator<Item = &'a String>) -> bool {
    inputs.into_iter().any(|input| {
        changed.iter().any(|path| {
            input.is_empty()
                || input == "."
                || path == input
                || path
                    .strip_prefix(input.as_str())
                    .is_some_and(|rest| rest.starts_with('/'))
        })
    })
}

fn names_of(checks: &[&TipCheck]) -> Vec<CheckName> {
    let mut names: Vec<CheckName> = checks.iter().map(|c| c.check.clone()).collect();
    names.sort();
    names.dedup();
    names
}

/// The last lines of a failure's output: the file's, when `output` is a file that a run on this
/// machine wrote (one of `own`), and otherwise the reference itself.
///
/// A cached result carries the reference that the machine that ran it stored, which on another
/// machine can be any path, so it is printed and never opened.
fn tail(output: &str, own: &HashSet<String>) -> String {
    let text = own
        .contains(output)
        .then(|| fs::read_to_string(output).ok())
        .flatten();
    // An empty file says nothing, so the reference is printed in its place.
    let Some(text) = text.filter(|text| !text.trim().is_empty()) else {
        return output.to_owned();
    };
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(OUTPUT_LINES)..].join("\n")
}
