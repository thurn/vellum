//! The traits that keep Ignite's parts apart.
//!
//! Each part that needs the clock, a command runner, the builds, git or the hub takes one of
//! these traits, so it can be tested against the in-memory fakes in [`crate::fakes`] before the
//! real implementation exists.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

mod command;
pub use command::{BuildFor, CommandSpec, Reserve};

use crate::ids::{CheckName, Commit, RecordId, Seq, TicketId, TreeId};
use crate::protocol::Usage;
use crate::protocol::cli::{TranscriptAppend, TranscriptPage};
use crate::protocol::hub::{
    AuditReport, BaselineFailure, BaselineResolution, CachedResult, Claim, CompileUnit,
    CulpritSearcher, ExplorationFind, FindFiled, FlakyReport, IncompleteReport, JusticiarAnswer,
    JusticiarCleared, JusticiarReport, JusticiarRequest, Landed, LandedCommit, LandedReply,
    LandingAttribution, LandingRegression, ListingKey, MachineFree, MetricsImport, NewResult,
    OpenRegression, Pause, Record, RegressionAttribution, RegressionFiled, RegressionReport,
    RegressionRetire, RegressionRetired, ReportFiled, Reservation, ResultKey, RevertFiled,
    Reverted, SessionTitle, StoredListing, TicketBrief, TipCheckFailures, TipClaim, TipClaimReply,
    TipUnclaimed, TipUnclaimedReply, TipVerified, TipWaiting, TipWaitingFiled, TrainGate, Verdict,
    VerdictKey,
};
use crate::protocol::tickets::{
    BatchReply, BatchRequest, FeedBatch, ImportReply, ImportRequest, LeaseOp, LeaseReply, Ticket,
    TicketDetail, TicketQuery, WholeTicket,
};
use crate::time::Timestamp;
use crate::tipround::{
    TipBudgetPlan, TipCandidate, TipCandidateUpdate, TipCosts, TipCostsRequest, TipCoverage,
    TipCoverageUpdate, TipRound, TipRoundFiled, TipSelection, TipSelectionUpdate,
};

mod error;

pub use error::{ACCESS_REFUSED, Error, Result, is_access_refusal, source_fault};

pub trait Clock: Send + Sync {
    fn now(&self) -> Timestamp;
}

/// How a supervised command ended.
#[derive(Clone, Debug, PartialEq)]
pub struct RunResult {
    /// The exit code; `None` if a signal ended it.
    pub exit: Option<i32>,
    /// The file that holds its whole output.
    pub output: PathBuf,
    pub usage: Usage,
    /// It ran past its hang limit and its supervisor ended it.
    pub hung: bool,
}

/// What a command gives up while it waits for cores, and takes back before it starts, so that it
/// never holds one of the two while it waits for the other.
pub trait Yields {
    /// The command has to wait for cores. Called again before each further wait.
    fn give_up(&self);

    /// The command has its cores. `false` when another command has what was given up, and then
    /// the cores go back.
    fn take_back(&self) -> bool;

    /// Waits until the command holds again what it gave up. `false` when it is not to run.
    fn wait_for_turn(&self) -> bool;

    /// The arguments to start the command with, when they changed since it asked for cores.
    /// Asked once, when the command has its cores and what it gave up.
    fn arguments(&self) -> Option<Vec<String>> {
        None
    }
}

pub trait Launcher: Send + Sync {
    /// Runs one command under a supervisor and waits for it.
    fn run(&self, spec: &CommandSpec) -> RunResult;

    /// [`Launcher::run`], except that a supervisor that could not be started is an error, which
    /// says why (such as a full disk). `run` gives such a command the same result as one a signal
    /// ended. A launcher that starts no supervisor never fails.
    fn try_run(&self, spec: &CommandSpec) -> std::io::Result<RunResult> {
        Ok(self.run(spec))
    }

    /// [`Launcher::run`], reporting the live output file when the supervisor starts it.
    fn run_with_output(&self, spec: &CommandSpec, output: &dyn Fn(&Path)) -> RunResult {
        let _ = output;
        self.run(spec)
    }

    /// [`Launcher::run_with_output`], giving up `held` while the command waits for cores. A
    /// launcher that cannot tell when a command waits keeps `held` throughout.
    fn run_yielding(
        &self,
        spec: &CommandSpec,
        held: &dyn Yields,
        output: &dyn Fn(&Path),
    ) -> RunResult {
        let _ = held;
        self.run_with_output(spec, output)
    }

    /// [`Launcher::run`], except that the command is ended once `cancelled` returns true, as
    /// when the client that asked for it has gone away. A launcher that cannot end a command
    /// runs it to the end.
    fn run_until(&self, spec: &CommandSpec, cancelled: &(dyn Fn() -> bool + Sync)) -> RunResult {
        let _ = cancelled;
        self.run(spec)
    }

    /// [`Launcher::run_until`], giving up `held` while the command waits for cores, as
    /// [`Launcher::run_yielding`] does.
    fn run_until_yielding(
        &self,
        spec: &CommandSpec,
        held: &dyn Yields,
        cancelled: &(dyn Fn() -> bool + Sync),
    ) -> RunResult {
        let _ = held;
        self.run_until(spec, cancelled)
    }

    /// Whether a command waits for cores on this machine now, so that optional work should give
    /// its own back. A launcher that cannot tell says yes.
    fn cores_wanted(&self) -> bool {
        true
    }
}

/// How a request for a build product was answered.
#[derive(Clone, Debug, PartialEq)]
pub enum BuildResult {
    /// The tree already held the product in this state; nothing ran.
    Current,
    /// A build ran (or was joined) and succeeded. `units` are the compiler processes it ran,
    /// as the compiler wrapper recorded them.
    Built {
        usage: Usage,
        units: Vec<CompileUnit>,
    },
    /// The build failed; its output is in the file named.
    Failed { output: PathBuf, usage: Usage },
}

/// Holds staged pending build requests active until dropped.
pub struct PendingGuard(#[allow(dead_code)] Option<Box<dyn std::any::Any + Send>>);

impl PendingGuard {
    pub fn new<T: Send + 'static>(value: T) -> Self {
        Self(Some(Box::new(value)))
    }

    pub fn empty() -> Self {
        Self(None)
    }
}

pub trait Builds: Send + Sync {
    /// Makes `product` current in `tree`, joining a build already running.
    fn ensure(&self, tree: &TreeId, product: &str, packages: &[String]) -> BuildResult;

    /// Run a private rebuild without publishing a product verdict. An empty
    /// list prepares or restores its outputs without counting instructions.
    fn counted(&self, _tree: &TreeId, _product: &str, _crates: &[String]) -> Result<BuildResult> {
        Err(Error::Invalid(
            "this build host cannot measure selected crates".to_owned(),
        ))
    }

    /// Admit an express build or report its end. Express commands run on reserved cores.
    fn express_build(
        &self,
        _tree: &Path,
        _output: &Path,
        _stage: crate::protocol::host::ExpressBuildStage,
    ) -> Result<()> {
        Ok(())
    }

    /// [`Builds::ensure`] for a command: the build runs in the command's class and is charged
    /// to its ticket and session, so that a landing's builds count as the landing's. An
    /// implementation that cannot tell builds apart ignores `who`.
    fn ensure_for(
        &self,
        tree: &TreeId,
        product: &str,
        packages: &[String],
        who: &BuildFor,
    ) -> BuildResult {
        let _ = who;
        self.ensure(tree, product, packages)
    }

    /// Build only the specified Cargo integration tests of one package. Hosts
    /// without target selection can prepare the full package as usual.
    fn ensure_tests(
        &self,
        tree: &TreeId,
        product: &str,
        packages: &[String],
        _tests: &crate::inputs::TestTargets,
        who: &BuildFor,
    ) -> BuildResult {
        self.ensure_for(tree, product, packages, who)
    }

    /// Make the first selection current. The same caller already holds a claim for the
    /// second selection, so a compatible build can prepare both. Only the first selection
    /// owns the result, even when the combined build fails.
    fn ensure_pair(
        &self,
        tree: &TreeId,
        product: &str,
        packages: &[String],
        next: &[String],
        who: &BuildFor,
    ) -> BuildResult {
        let requests = [packages, next].map(|p| (product.to_owned(), p.to_vec(), who.clone()));
        let _pending = self.stage_pending(tree, &requests);
        self.ensure_for(tree, product, packages, who)
    }

    /// Select the packages the build will compile. A subset that changes shared features
    /// expands to the whole workspace. Listings and test commands use the same selection.
    fn selected(&self, tree: &TreeId, product: &str, packages: &[String]) -> Vec<String> {
        let _ = (tree, product);
        packages.to_vec()
    }

    /// Whether the exact build request is current at these inputs. A warm tree is insufficient.
    fn current(&self, _tree: &TreeId, _product: &str, _packages: &[String]) -> bool {
        false
    }

    /// Whether `tree` has built `product` before, so that making it current is an incremental
    /// rebuild rather than a cold build. The landing gate builds no product a tree has never
    /// built for checks chosen by score. An implementation that cannot tell says it has.
    fn has_built(&self, tree: &TreeId, product: &str) -> bool {
        let _ = (tree, product);
        true
    }

    /// Forgets what `tree` holds, after its build directories were deleted, so the next
    /// request builds instead of answering that the product is current.
    fn forget(&self, tree: &TreeId) {
        let _ = tree;
    }

    /// Runs `release`, which deletes files on the volume at `volume` and may do so while
    /// builds run. An implementation that reserves disk room for running builds keeps the
    /// space this frees from counting as room those builds have yet to write.
    fn releasing(&self, volume: &Path, release: &mut dyn FnMut()) {
        let _ = volume;
        release();
    }

    /// A seed donor reports products whose output directories are all under `dirs`.
    fn held_in(&self, tree: &TreeId, dirs: &[String]) -> BTreeSet<String> {
        let _ = (tree, dirs);
        BTreeSet::new()
    }

    /// A copied product is warm for seeding but has no matching input proof.
    fn copy_held(&self, from: &TreeId, to: &TreeId, dirs: &[String]) {
        let _ = (from, to, dirs);
    }

    /// Registers requests already known to be about to build in `tree`, so the first build
    /// can combine compatible requests without waiting. An empty package selection here
    /// represents a standalone program.
    /// Dropping the returned guard withdraws any requests that have not started.
    fn stage_pending(
        &self,
        _tree: &TreeId,
        _requests: &[(String, Vec<String>, BuildFor)],
    ) -> PendingGuard {
        PendingGuard::empty()
    }
}

mod git;
pub use git::{Git, LineChanges, Push, Rebase, RevertOutcome, Undone};

pub trait Hub: Send + Sync {
    fn lookup(&self, keys: &[ResultKey]) -> Result<Vec<Option<CachedResult>>>;
    fn store(&self, results: &[NewResult]) -> Result<()>;
    fn next(&self, free: &MachineFree) -> Result<Option<Reservation>>;
    /// Gives back an unclaimed reservation without changing the ticket or any claim.
    fn refuse_reservation(&self, _reservation: &Reservation) -> Result<()> {
        Err(Error::Invalid(
            "this hub cannot refuse reservations".to_owned(),
        ))
    }
    /// `POST /next` with `explain` set: a reservation, or nothing with the hub's reason, for
    /// `ignite status`. A hub that gives no reason answers as [`Hub::next`] does.
    fn next_explained(&self, free: &MachineFree) -> Result<crate::protocol::hub::NextReply> {
        use crate::protocol::hub::NextReply;
        Ok(self
            .next(free)?
            .map_or(NextReply::Nothing(None), NextReply::Reserved))
    }
    fn stack(
        &self,
        _request: &crate::protocol::hub::StackRequest,
    ) -> Result<crate::protocol::hub::StackReply> {
        Err(Error::Invalid(
            "This hub does not support in-tree speculation".into(),
        ))
    }
    fn claim(&self, claim: &Claim) -> Result<TicketBrief>;
    fn landed(&self, landed: &Landed) -> Result<LandedReply>;
    /// Keep gate attribution when a released ticket moves to another machine.
    fn gate_observation(&self, _observation: &crate::protocol::hub::GateObservation) -> Result<()> {
        Ok(())
    }
    fn lease(&self, name: &str, op: LeaseOp) -> Result<LeaseReply>;
    /// Whether a landing may push without the integration branch's lease once this hub has
    /// given no usable answer for a few minutes. The remote refuses a push that lost the race.
    fn lands_without_lease(&self) -> bool {
        false
    }
    /// Whether each request takes about a second, as a cloud session's do. Command records for
    /// such a hub are queued and sent together, and a result it lacks is not asked for again at
    /// once. It takes no results either, so nothing needs the ID of a record.
    fn is_distant(&self) -> bool {
        false
    }
    fn feed(&self, since: Seq, wait_s: u32) -> Result<FeedBatch>;
    fn records(&self, batch: &[Record]) -> Result<()>;
    /// Sends records as [`Hub::records`] does and returns the IDs the hub gave them, in order,
    /// so a report can name the record of a run. A hub that does not number records returns
    /// none.
    fn numbered_records(&self, batch: &[Record]) -> Result<Vec<RecordId>> {
        self.records(batch).map(|()| Vec::new())
    }
    /// Sends one machine's new efficiency rows (`POST /metrics/import`).
    fn metrics(&self, import: &MetricsImport) -> Result<()>;
    /// Reports a check that failed, then passed at once on the same inputs (`POST /flaky`).
    fn flaky(&self, report: &FlakyReport) -> Result<()>;
    /// Sends the flakes observed together so upkeep can distinguish a machine fault.
    fn flaky_batch(&self, reports: &[FlakyReport]) -> Result<()> {
        reports.iter().try_for_each(|report| self.flaky(report))
    }
    /// Reports the title a desktop session shows (`POST /session-titles`). A hub that keeps no
    /// titles accepts and drops it.
    fn session_title(&self, _title: &SessionTitle) -> Result<()> {
        Ok(())
    }
    /// Sends digest lines of CLI workers' transcripts (`POST /transcripts/append`). The hub
    /// stores a line it already has once, so sending a line again is harmless. A hub that keeps
    /// no transcripts accepts and drops them.
    fn transcripts(&self, _append: &TranscriptAppend) -> Result<()> {
        Ok(())
    }
    /// One page of the digest of the session `target` names, a session ID or a ticket (the last
    /// session that worked it), with the lines stored after `after`
    /// (`GET /transcripts/<target>`). `None` when the hub knows no such session or ticket. A hub
    /// that keeps no transcripts answers `None`.
    fn transcript_page(&self, _target: &str, _after: i64) -> Result<Option<TranscriptPage>> {
        Ok(None)
    }
    /// Claims one batch of one family's checks at a tip, so two machines never run the same
    /// batch (`POST /tips/claim`).
    fn tip_claim(&self, claim: &TipClaim) -> Result<TipClaimReply>;
    /// Which of one family's checks at a tip no other machine holds or has answered, asked
    /// before a round builds the family (`POST /tips/unclaimed`). A caller treats an error as
    /// "all of them", so a hub that cannot answer never loses a check.
    fn tip_unclaimed(&self, _ask: &TipUnclaimed) -> Result<TipUnclaimedReply> {
        Err(not_supported("list a tip's unclaimed checks"))
    }
    /// Sets a tip's verification state (`POST /tips/verified`).
    fn tip_verified(&self, verified: &TipVerified) -> Result<()>;
    /// A successful push can include evidence for each commit the verifier advanced.
    fn tip_promoted(&self, report: &crate::protocol::promotion::VerifiedPrefix) -> Result<()> {
        self.tip_verified(&report.verified)
    }
    /// Records failures for diagnostics while a tip is still running.
    fn tip_check_failures(&self, _failures: &TipCheckFailures) -> Result<()> {
        Ok(())
    }
    /// Failed checks recorded for `commit`, from its tip verdict or observed failures, if any.
    fn tip_failures_at(&self, _commit: &Commit) -> Result<Option<TipCheckFailures>> {
        Ok(None)
    }
    fn native_sweep(
        &self,
        _request: &crate::tipround::native::Request,
    ) -> Result<crate::tipround::native::Reply> {
        Err(not_supported("scheduled native checks"))
    }
    /// Poll or update a coalesced round. An older hub cannot reserve its shared budget.
    fn candidate_round(
        &self,
        _command: &crate::tipround::shared::Command,
    ) -> Result<crate::tipround::shared::Reply> {
        Err(not_supported("shared candidate rounds"))
    }

    /// The candidate automatic tip rounds share (`GET /tips/candidate`).
    fn tip_candidate(&self) -> Result<Option<TipCandidate>>;
    /// Replaces the candidate if it still matches (`POST /tips/candidate/update`).
    fn update_tip_candidate(&self, update: &TipCandidateUpdate) -> Result<bool>;
    /// The native result keys the platform's verifier put after the budget at this candidate.
    fn tip_budget(
        &self,
        _commit: &Commit,
        _platform: crate::config::Os,
    ) -> Result<Option<TipBudgetPlan>> {
        Ok(None)
    }

    /// Shares the budget decision while the hub still has the same candidate.
    fn put_tip_budget(&self, _plan: &TipBudgetPlan) -> Result<bool> {
        Err(not_supported("share the native tip budget"))
    }

    /// The portable and native budget decisions already fixed for this candidate.
    fn tip_selection(&self, _commit: &Commit) -> Result<Option<TipSelection>> {
        Ok(None)
    }

    /// Adds a budget decision. False means the candidate or decision changed before the
    /// write. An older hub that has no selection endpoint returns None.
    fn update_tip_selection(&self, _update: &TipSelectionUpdate) -> Result<Option<bool>> {
        Ok(None)
    }

    /// The platforms' verification coverage (`GET /tips/coverage`).
    fn tip_coverage(&self) -> Result<TipCoverage> {
        Ok(TipCoverage::default())
    }
    /// Updates coverage, with `false` when another round changed it (`POST /tips/coverage/update`).
    fn update_tip_coverage(&self, _update: &TipCoverageUpdate) -> Result<bool> {
        Err(not_supported("update tip coverage"))
    }
    /// Reports a regression; the hub files or reopens its ticket (`POST /regressions`).
    fn regression(&self, report: &RegressionReport) -> Result<RegressionFiled>;
    fn train_regression(
        &self,
        _report: &crate::protocol::hub::TrainRegression,
    ) -> Result<RegressionFiled> {
        Err(not_supported("report a train failure"))
    }
    /// Records a failure confirmed by a landing and makes its attribution available separately.
    fn landing_regression(&self, failure: &LandingRegression) -> Result<RegressionFiled> {
        self.regression(&failure.report)
    }
    /// A cloud hub requires independent evidence before its gate can leave out a failed check.
    fn resolve_cloud_baseline(
        &self,
        _evidence: Option<&BaselineFailure>,
    ) -> Result<Option<BaselineResolution>> {
        Ok(None)
    }
    /// What the hub knows of checks that fail with a landing's change, and which landing compares
    /// them with `staging` (`POST /comparisons`). A hub older than the route is an error, and
    /// the landing then compares them itself.
    fn comparisons(
        &self,
        _request: &crate::protocol::hub::ComparisonRequest,
    ) -> Result<crate::protocol::hub::ComparisonReply> {
        Err(not_supported("share comparisons with staging"))
    }
    /// Tells the hub that a build fails at `staging` (`POST /broken-builds`), which files the
    /// ticket that repairs it. A hub older than the route is an error, and the landing goes on.
    fn broken_build(
        &self,
        _report: &crate::protocol::hub::BrokenBuildReport,
    ) -> Result<crate::protocol::hub::BrokenBuildFiled> {
        Err(not_supported("file a ticket for a broken build"))
    }
    /// Counts landings that ended in a rebase conflict, and protects the next landing of a ticket
    /// that lost several (`POST /landing-protection`). A hub older than the route is an error,
    /// and landings then protect nothing.
    fn landing_protection(
        &self,
        _request: &crate::protocol::hub::ProtectionRequest,
    ) -> Result<crate::protocol::hub::ProtectionReply> {
        Err(not_supported("protect a landing"))
    }
    /// The next pending culprit search this machine should run: one it reported itself, or one
    /// a slower machine handed off for which this is the fastest free machine.
    fn next_landing_attribution(&self) -> Result<Option<LandingAttribution>> {
        Ok(None)
    }
    /// Whether this machine still owns this exact pending search. An older hub without the
    /// lookup keeps the search running.
    fn landing_attribution_current(&self, _pending: &LandingAttribution) -> Result<bool> {
        Ok(true)
    }
    /// The faster machine that should run the culprit search for `check`, which failed here, or
    /// `None` to search here (`GET /regressions/searcher`).
    fn culprit_searcher(&self, _check: &CheckName) -> Result<Option<CulpritSearcher>> {
        Ok(None)
    }
    /// Records a failure whose culprit search a faster machine runs later
    /// (`POST /regressions/handoff`).
    fn handoff_regression(&self, failure: &LandingRegression) -> Result<RegressionFiled> {
        self.regression(&failure.report)
    }
    /// Adds search diagnostics to the original open failure.
    fn attribute_regression(&self, _attribution: &RegressionAttribution) -> Result<()> {
        Err(not_supported("attribute a landing regression"))
    }
    /// Every check with an open regression and the open ticket that holds it, including checks
    /// the hub grouped onto another check's ticket (`GET /regressions/open`).
    fn open_regressions(&self) -> Result<Vec<OpenRegression>> {
        Err(not_supported("list open regressions"))
    }
    /// Only the repair's own landing must run a scheduled native failure.
    fn gate_regressions(&self, _ticket: &TicketId) -> Result<Vec<OpenRegression>> {
        self.open_regressions()
    }
    /// What the landing gate of `ticket` runs when the ticket repairs a release train or adapts
    /// such a repair to staging; `None` for every other ticket, whose gate is the ordinary one.
    fn train_gate(&self, _ticket: &TicketId) -> Result<Option<TrainGate>> {
        Ok(None)
    }
    /// Restores checks passed by a gate on the current staging commit.
    fn restore_regressions(&self, _proof: &crate::protocol::hub::RegressionRestore) -> Result<()> {
        Err(not_supported("restore switched-off checks"))
    }
    /// Retires a deleted check's regression (`POST /regressions/retire`). With
    /// `retire.listed_at` set, a landing's own listing is the evidence, for a landing that has no
    /// commit of its own to push.
    fn retire_regression(&self, _retire: &RegressionRetire) -> Result<RegressionRetired> {
        Err(not_supported("retire a regression"))
    }
    /// Every check whose regression ticket is closed (`GET /regressions/closed`).
    fn closed_regressions(&self) -> Result<Vec<CheckName>> {
        Err(not_supported("list closed regressions"))
    }
    /// Landed repairs for the reported result keys at an old tip. An older hub returns none.
    fn regression_repairs(
        &self,
        _failures: &TipCheckFailures,
    ) -> Result<Vec<crate::protocol::hub::RegressionRepair>> {
        Ok(Vec::new())
    }
    /// Exchange opt-in audit work with a supporting hub.
    fn audit_work(
        &self,
        _request: &crate::explore::AuditRequest,
    ) -> Result<crate::explore::AuditReply> {
        Err(not_supported("schedule audits"))
    }
    /// Reports a cache audit whose rerun disagreed with the cached result (`POST /audits`).
    fn audit(&self, report: &AuditReport) -> Result<ReportFiled>;
    /// Reports a failed exploration check (`POST /finds`).
    fn find(&self, find: &ExplorationFind) -> Result<FindFiled>;

    /// Which ticket landed each of `commits`, leaving out commits no landing recorded
    /// (`POST /landings/lookup`).
    fn landed_commits(&self, commits: &[Commit]) -> Result<Vec<LandedCommit>> {
        let _ = commits;
        Err(not_supported("look up landings"))
    }

    /// The stored listing of each key, in order, or `None` where the hub has none
    /// (`POST /listings/lookup`).
    fn listings(&self, keys: &[ListingKey]) -> Result<Vec<Option<String>>> {
        let _ = keys;
        Err(not_supported("look up listings"))
    }

    /// Which of the listing keys the hub already has, in the order asked.
    fn listing_presence(&self, keys: &[ListingKey]) -> Result<Vec<bool>> {
        Ok(self.listings(keys)?.iter().map(Option::is_some).collect())
    }

    /// Stores a family's listing for every machine to reuse (`POST /listings/store`).
    fn store_listing(&self, listing: &StoredListing) -> Result<()> {
        let _ = listing;
        Err(not_supported("store a listing"))
    }

    /// Reports a check that stayed incomplete, or a family that cannot be listed; the hub files
    /// one ticket per signature (`POST /incomplete`).
    fn incomplete(&self, report: &IncompleteReport) -> Result<ReportFiled> {
        let _ = report;
        Err(not_supported("report an incomplete check"))
    }

    /// Reports a tip that has waited an hour on another platform's checks; the hub files a
    /// ticket naming each machine that runs it (`POST /tips/waiting`).
    fn tip_waiting(&self, waiting: &TipWaiting) -> Result<TipWaitingFiled> {
        let _ = waiting;
        Err(not_supported("report a waiting tip"))
    }

    /// The check costs and claim length that a round at `request.commit` cuts one family's
    /// batches by, frozen by the hub the first time any machine asks, so every machine cuts the
    /// same batches (`POST /tips/costs`).
    fn tip_costs(&self, request: &TipCostsRequest) -> Result<TipCosts> {
        let _ = request;
        Err(not_supported("give tip costs"))
    }

    /// Records one finished tip verification round. When the round asks for an improvement
    /// ticket, the hub files one or reuses the open one (`POST /tips/rounds`).
    fn tip_round(&self, round: &TipRound) -> Result<TipRoundFiled> {
        let _ = round;
        Err(not_supported("record tip rounds"))
    }

    /// The newest tip verification round any machine recorded (`GET /tips/rounds/last`).
    fn last_tip_round(&self) -> Result<Option<TipRound>> {
        Err(not_supported("give the last tip round"))
    }

    /// Each class's rate of check commands for today, which converts the two budgets from
    /// seconds to instructions (`GET /rates`).
    fn rates(&self) -> Result<crate::budget::ClassRates> {
        Err(not_supported("give the class rates"))
    }

    /// Reports an emergency; the hub files or comments on a justiciar ticket
    /// (`POST /justiciar`).
    fn justiciar(&self, report: &JusticiarReport) -> Result<ReportFiled> {
        let _ = report;
        Err(not_supported("report an emergency"))
    }

    /// Sends a session's request for a justiciar, which files nothing when the session still has
    /// to say whether an open ticket is the same emergency (`POST /justiciar`).
    fn ask_justiciar(&self, request: &JusticiarRequest) -> Result<JusticiarAnswer> {
        self.justiciar(&request.report)
            .map(|filed| JusticiarAnswer {
                ticket: Some(filed.ticket),
                ..JusticiarAnswer::default()
            })
    }

    /// Reports recovery from a machine's emergency (`POST /justiciar/cleared`).
    fn justiciar_cleared(&self, report: &JusticiarCleared) -> Result<()> {
        let _ = report;
        Err(not_supported("report recovery from an emergency"))
    }

    /// One ticket with its comments (`GET /tickets/<id>`).
    fn ticket(&self, id: &TicketId) -> Result<TicketDetail> {
        Err(not_supported(&format!("read the ticket {id}")))
    }

    /// The tickets matching `query` (`GET /tickets`).
    fn tickets(&self, query: &TicketQuery) -> Result<Vec<Ticket>> {
        let _ = query;
        Err(not_supported("list tickets"))
    }

    /// Whole tickets with their edges, comments, history and aliases (`GET /export`): when
    /// `ids` is empty, the next page in ID order after `after` (empty at the end); otherwise
    /// each of `ids` that exists, at most 200.
    fn export(&self, after: Option<&TicketId>, ids: &[TicketId]) -> Result<Vec<WholeTicket>> {
        let _ = (after, ids);
        Err(not_supported("export tickets"))
    }

    /// Writes up to 200 whole tickets (`POST /import`).
    fn import(&self, request: &ImportRequest) -> Result<ImportReply> {
        let _ = request;
        Err(not_supported("import tickets"))
    }

    /// Applies every operation or none (`POST /batch`).
    fn batch(&self, request: &BatchRequest) -> Result<BatchReply> {
        let _ = request;
        Err(not_supported("write a batch"))
    }

    /// Pauses or resumes hand-offs to one machine or to all (`POST /pause`).
    fn pause(&self, pause: &Pause) -> Result<()> {
        let _ = pause;
        Err(not_supported("pause hand-offs"))
    }

    /// Orders a machine to shed build tickets at its next heartbeat (`POST /shed`).
    fn shed(&self, order: &crate::protocol::hub::shed::ShedOrder) -> Result<()> {
        let _ = order;
        Err(not_supported("order a machine to shed"))
    }

    /// Gives the hub an `ignite pool stop` order for the machine that holds the ticket, which
    /// gets it at its next heartbeat (`POST /stop`).
    fn stop(&self, order: &crate::protocol::hub::stop::StopOrder) -> Result<()> {
        let _ = order;
        Err(not_supported("order a worker stopped"))
    }

    /// Names a machine at least twice as fast that can take a pool worker's landing now
    /// (`POST /landing/move`, see `crate::protocol::hub::landing_move`).
    fn landing_move(
        &self,
        ask: &crate::protocol::hub::landing_move::LandingMove,
    ) -> Result<crate::protocol::hub::landing_move::LandingMoveReply> {
        let _ = ask;
        Err(not_supported("move a landing"))
    }

    /// The landed commits still waiting for the release ref, oldest first
    /// (`POST /releases/pending`, see `crate::protocol::hub::release_queue`).
    fn pending_releases(
        &self,
        ask: &crate::protocol::hub::release_queue::PendingReleasesAsk,
    ) -> Result<crate::protocol::hub::release_queue::PendingReleases> {
        let _ = ask;
        Err(not_supported("list the release queue"))
    }

    /// Reports how a queued release commit was settled (`POST /releases/settled`).
    fn release_settled(
        &self,
        settled: &crate::protocol::hub::release_queue::ReleaseSettled,
    ) -> Result<()> {
        let _ = settled;
        Err(not_supported("settle a queued release"))
    }

    /// Releases an absent worker's claim with its version as a precondition.
    fn recover_release(&self, release: &crate::protocol::hub::Release) -> Result<()> {
        let _ = release;
        Err(not_supported("recover a claim"))
    }

    /// Records what a machine shed in the fleet's recent changes (`POST /shed/done`).
    fn shed_done(&self, done: &crate::protocol::hub::shed::ShedDone) -> Result<()> {
        let _ = done;
        Err(not_supported("record a shed"))
    }

    /// Edits a registered machine's state through the versioned fleet settings API.
    fn set_fleet_machine_state(
        &self,
        machine: &crate::ids::MachineId,
        state: crate::fleet::MachineState,
        actor: Option<&str>,
    ) -> Result<()> {
        let _ = (machine, state, actor);
        Err(not_supported("change a fleet machine's state"))
    }

    /// Declares, renews or adds to the emergency pause (`POST /emergency`); the reply is the
    /// emergency after the change.
    fn emergency(
        &self,
        change: &crate::protocol::emergency::EmergencyChange,
    ) -> Result<Option<crate::protocol::emergency::Emergency>> {
        let _ = change;
        Err(not_supported("change the emergency"))
    }

    /// The emergency in force at the hub (`GET /emergency`), which a landing asks for just
    /// before it pushes.
    fn emergency_in_force(&self) -> Result<Option<crate::protocol::emergency::Emergency>> {
        Err(not_supported("give the emergency in force"))
    }

    /// The latest changes to the emergency, oldest first (`GET /emergency/history`).
    fn emergency_history(&self) -> Result<crate::protocol::emergency::EmergencyHistory> {
        Err(not_supported("give the emergency's history"))
    }

    /// How long each check family has waited for a verdict at `master`, as upkeep last measured
    /// it for the verdict bound (`GET /fleet`). `None` before it is measured, and from a hub
    /// that does not say.
    fn verdict_ages(&self) -> Result<Option<crate::tipround::shared::train::VerdictAges>> {
        Ok(None)
    }

    /// The Ignite commit the hub and each registered machine runs (`GET /machines/versions`).
    fn fleet_versions(&self) -> Result<crate::protocol::fleet::FleetVersions> {
        Err(not_supported("give the fleet's versions"))
    }

    /// The verdict stored for `key`, or `None` when no gate has passed for it
    /// (`POST /verdicts/lookup`).
    fn verdict(&self, key: &VerdictKey) -> Result<Option<Verdict>> {
        let _ = key;
        Err(not_supported("look up verdicts"))
    }

    /// Stores a gate that passed with nothing incomplete, for every machine to land by
    /// (`POST /verdicts/store`).
    fn store_verdict(&self, verdict: &Verdict) -> Result<()> {
        let _ = verdict;
        Err(not_supported("store a verdict"))
    }

    /// Reports a landing a tip round reverted because a build check failed with it; the hub
    /// reopens its ticket at P0, or files a new P0 ticket when no landing recorded the commits
    /// (`POST /reverted`).
    fn reverted(&self, reverted: &Reverted) -> Result<RevertFiled> {
        let _ = reverted;
        Err(not_supported("report a reverted landing"))
    }
}

/// The error of a [`Hub`] method that an implementation does not provide yet.
fn not_supported(what: &str) -> Error {
    Error::Invalid(format!("this hub client cannot {what} yet"))
}
