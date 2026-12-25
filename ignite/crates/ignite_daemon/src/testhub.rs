//! A hub for tests that sees every call. It delegates to a [`FakeHub`], tells a spy the name of
//! each method before the call is made, and answers chosen methods with an error instead.

use std::sync::Arc;

use ignite_core::fakes::FakeHub;
use ignite_core::ids::{Commit, RecordId, Seq, TicketId};
use ignite_core::protocol::hub::{
    AuditReport, CachedResult, Claim, ExplorationFind, FindFiled, FlakyReport, IncompleteReport,
    Landed, LandedCommit, LandedReply, MachineFree, MetricsImport, NewResult, OpenRegression,
    Pause, Record, RegressionFiled, RegressionReport, ReportFiled, Reservation, ResultKey,
    RevertFiled, Reverted, TicketBrief, TipClaim, TipClaimReply, TipUnclaimed, TipUnclaimedReply,
    TipVerified, TipWaiting, TipWaitingFiled,
};
use ignite_core::protocol::tickets::{
    BatchReply, BatchRequest, FeedBatch, LeaseOp, LeaseReply, Ticket, TicketDetail, TicketQuery,
};
use ignite_core::tipround::{TipCandidate, TipCandidateUpdate, TipRound, TipRoundFiled};
use ignite_core::traits::{Error, Hub, Result};

type Spy = Box<dyn Fn(&str) + Send + Sync>;
type Refuse = Box<dyn Fn(&str) -> Option<Error> + Send + Sync>;
type Commands = Arc<std::sync::Mutex<Vec<ignite_core::tipround::shared::Command>>>;

pub struct SpyHub {
    inner: Arc<FakeHub>,
    candidate_store: Option<std::sync::Arc<std::sync::Mutex<rusqlite::Connection>>>,
    candidate_log: Option<Commands>,
    clock: Option<Arc<dyn ignite_core::traits::Clock>>,
    candidate_writer: Option<ignite_core::ids::MachineId>,
    spy: Spy,
    refuse: Refuse,
}

impl SpyHub {
    pub fn new(inner: Arc<FakeHub>) -> Self {
        Self {
            inner,
            candidate_store: None,
            candidate_log: None,
            clock: None,
            candidate_writer: None,
            spy: Box::new(|_| {}),
            refuse: Box::new(|_| None),
        }
    }

    pub fn with_clock(mut self, clock: Arc<dyn ignite_core::traits::Clock>) -> Self {
        self.clock = Some(clock);
        self
    }

    fn now(&self) -> ignite_core::time::Timestamp {
        self.clock
            .as_ref()
            .map_or(ignite_core::time::Timestamp::EPOCH, |c| c.now())
    }

    pub fn with_verifier(mut self, machine: ignite_core::ids::MachineId) -> Self {
        self.candidate_writer = Some(machine);
        self
    }

    pub fn with_candidates(mut self, store: Arc<std::sync::Mutex<rusqlite::Connection>>) -> Self {
        self.candidate_store = Some(store);
        self
    }

    /// Appends every shared candidate command to `log` before the store applies it.
    #[must_use]
    pub fn recording_candidates(mut self, log: Commands) -> Self {
        self.candidate_log = Some(log);
        self
    }

    /// Calls `spy` with the method's name at the start of every call.
    #[must_use]
    pub fn spying(mut self, spy: impl Fn(&str) + Send + Sync + 'static) -> Self {
        self.spy = Box::new(spy);
        self
    }

    /// Answers every method for which `refuse` returns an error with that error.
    #[must_use]
    pub fn refusing(
        mut self,
        refuse: impl Fn(&str) -> Option<Error> + Send + Sync + 'static,
    ) -> Self {
        self.refuse = Box::new(refuse);
        self
    }

    fn gate(&self, name: &str) -> Result<()> {
        (self.spy)(name);
        (self.refuse)(name).map_or(Ok(()), Err)
    }
}

impl Hub for SpyHub {
    fn lookup(&self, keys: &[ResultKey]) -> Result<Vec<Option<CachedResult>>> {
        self.gate("lookup")?;
        self.inner.lookup(keys)
    }
    fn store(&self, results: &[NewResult]) -> Result<()> {
        self.gate("store")?;
        self.inner.store(results)
    }
    fn next(&self, free: &MachineFree) -> Result<Option<Reservation>> {
        self.gate("next")?;
        self.inner.next(free)
    }
    fn claim(&self, claim: &Claim) -> Result<TicketBrief> {
        self.gate("claim")?;
        self.inner.claim(claim)
    }
    fn landed(&self, landed: &Landed) -> Result<LandedReply> {
        self.gate("landed")?;
        self.inner.landed(landed)
    }
    fn lease(&self, name: &str, op: LeaseOp) -> Result<LeaseReply> {
        self.gate("lease")?;
        if let (Some(store), Some(writer)) = (&self.candidate_store, &self.candidate_writer) {
            return ignite_store::hub::leases::apply(
                &mut store.lock().unwrap(),
                name,
                &op,
                writer.as_str(),
                self.now(),
            )
            .map_err(|e| Error::Conflict(e.to_string()));
        }
        self.inner.lease(name, op)
    }
    fn feed(&self, since: Seq, wait_s: u32) -> Result<FeedBatch> {
        self.gate("feed")?;
        self.inner.feed(since, wait_s)
    }
    fn records(&self, batch: &[Record]) -> Result<()> {
        self.gate("records")?;
        self.inner.records(batch)
    }
    fn numbered_records(&self, batch: &[Record]) -> Result<Vec<RecordId>> {
        self.gate("records")?;
        self.inner.numbered_records(batch)
    }
    fn metrics(&self, import: &MetricsImport) -> Result<()> {
        self.gate("metrics")?;
        self.inner.metrics(import)
    }
    fn flaky(&self, report: &FlakyReport) -> Result<()> {
        self.gate("flaky")?;
        self.inner.flaky(report)
    }
    /// With a candidate store, the store decides, as the hub's `/tips/claim` does: its refusals
    /// of train batches reach the verifier. The fake still records the ask.
    fn tip_claim(&self, claim: &TipClaim) -> Result<TipClaimReply> {
        self.gate("tip_claim")?;
        let Some(store) = &self.candidate_store else {
            return self.inner.tip_claim(claim);
        };
        let reply = ignite_store::hub::tips::claim(&store.lock().unwrap(), claim, self.now())
            .map_err(|e| Error::Conflict(e.to_string()))?;
        self.inner.tip_claim(claim)?;
        Ok(reply)
    }
    fn tip_unclaimed(&self, ask: &TipUnclaimed) -> Result<TipUnclaimedReply> {
        self.gate("tip_unclaimed")?;
        self.inner.tip_unclaimed(ask)
    }
    fn audit_work(
        &self,
        request: &ignite_core::explore::AuditRequest,
    ) -> Result<ignite_core::explore::AuditReply> {
        self.gate("audit_work")?;
        let store = self.candidate_store.as_ref().expect("test audit store");
        ignite_store::hub::audits::work(
            &mut store.lock().unwrap(),
            "host",
            request,
            ignite_core::time::Timestamp::EPOCH,
        )
        .map_err(|e| Error::Conflict(e.to_string()))
    }

    fn candidate_round(
        &self,
        command: &ignite_core::tipround::shared::Command,
    ) -> Result<ignite_core::tipround::shared::Reply> {
        if self.candidate_store.is_none()
            && matches!(command, ignite_core::tipround::shared::Command::Recovery)
        {
            return Ok(ignite_core::tipround::shared::Reply::default());
        }
        // A train renewal has a name of its own, so a test can make it alone fail.
        if let ignite_core::tipround::shared::Command::Train(request) = command
            && matches!(
                request.action,
                ignite_core::tipround::shared::train::Action::Renew(_)
            )
        {
            self.gate("train_renew")?;
        }
        // So is a verifier's question whether its train lease is still current.
        if let ignite_core::tipround::shared::Command::Train(request) = command
            && matches!(
                request.action,
                ignite_core::tipround::shared::train::Action::Held(_)
            )
        {
            self.gate("train_held")?;
        }
        // So is a verifier's evidence, so a test can make the hub refuse it.
        if let ignite_core::tipround::shared::Command::Train(request) = command
            && matches!(
                request.action,
                ignite_core::tipround::shared::train::Action::Evidence { .. }
                    | ignite_core::tipround::shared::train::Action::EvidencePart { .. }
            )
        {
            self.gate("train_evidence")?;
        }
        let store = self.candidate_store.as_ref().expect("test candidate store");
        if let Some(log) = &self.candidate_log {
            log.lock().unwrap().push(command.clone());
        }
        if let Some(writer) = &self.candidate_writer {
            return ignite_store::hub::candidate_round::apply_with_handoff(
                &mut store.lock().unwrap(),
                writer,
                command,
                self.now(),
                ignite_hub::upkeep::reverted::handoff,
            )
            .map_err(|e| Error::Conflict(e.to_string()));
        }
        ignite_store::hub::candidate_round::apply(
            &mut store.lock().unwrap(),
            command,
            ignite_core::time::Timestamp::EPOCH,
        )
        .map_err(|e| Error::Conflict(e.to_string()))
    }

    fn justiciar(
        &self,
        report: &ignite_core::protocol::hub::JusticiarReport,
    ) -> Result<ReportFiled> {
        self.gate("justiciar")?;
        self.inner.justiciar(report)
    }

    fn tip_candidate(&self) -> Result<Option<TipCandidate>> {
        self.gate("tip_candidate")?;
        if let Some(store) = &self.candidate_store {
            return ignite_store::hub::tips::candidate(&store.lock().unwrap())
                .map_err(|e| Error::Conflict(e.to_string()));
        }
        self.inner.tip_candidate()
    }
    fn update_tip_candidate(&self, update: &TipCandidateUpdate) -> Result<bool> {
        self.gate("update_tip_candidate")?;
        self.inner.update_tip_candidate(update)
    }
    fn tip_promoted(
        &self,
        report: &ignite_core::protocol::promotion::VerifiedPrefix,
    ) -> Result<()> {
        if self.candidate_writer.is_some() {
            let store = self.candidate_store.as_ref().expect("test candidate store");
            ignite_store::hub::tips::verified_prefix_by(
                &mut store.lock().unwrap(),
                self.candidate_writer.as_ref(),
                report,
                self.now(),
            )
            .map_err(|e| Error::Conflict(e.to_string()))?;
        }
        self.tip_verified(&report.verified)
    }
    fn verdict_ages(&self) -> Result<Option<ignite_core::tipround::shared::train::VerdictAges>> {
        self.gate("verdict_ages")?;
        self.candidate_store.as_ref().map_or(Ok(None), |store| {
            ignite_store::hub::verdict_ages::stored(&store.lock().unwrap())
                .map_err(|e| Error::Conflict(e.to_string()))
        })
    }
    fn tip_coverage(&self) -> Result<ignite_core::tipround::TipCoverage> {
        self.inner.tip_coverage()
    }
    fn update_tip_coverage(
        &self,
        update: &ignite_core::tipround::TipCoverageUpdate,
    ) -> Result<bool> {
        self.inner.update_tip_coverage(update)
    }
    fn tip_verified(&self, verified: &TipVerified) -> Result<()> {
        self.gate("tip_verified")?;
        self.inner.tip_verified(verified)
    }
    fn tip_round(&self, round: &TipRound) -> Result<TipRoundFiled> {
        self.gate("tip_round")?;
        self.inner.tip_round(round)
    }
    fn regression_repairs(
        &self,
        failures: &ignite_core::protocol::hub::TipCheckFailures,
    ) -> Result<Vec<ignite_core::protocol::hub::RegressionRepair>> {
        self.gate("regression_repairs")?;
        self.inner.regression_repairs(failures)
    }
    fn train_regression(
        &self,
        report: &ignite_core::protocol::hub::TrainRegression,
    ) -> Result<RegressionFiled> {
        let machine = self.candidate_writer.as_ref().unwrap().as_str();
        let author = ignite_hub::upkeep::filing::Author {
            machine,
            actor: "verifier",
        };
        let id = ignite_hub::upkeep::regressions::file_train(
            &mut self.candidate_store.as_ref().unwrap().lock().unwrap(),
            author,
            report,
            self.now(),
        )
        .map_err(|e| Error::Conflict(e.to_string()))?;
        Ok(RegressionFiled {
            ticket: TicketId::new(id).unwrap(),
        })
    }
    fn regression(&self, report: &RegressionReport) -> Result<RegressionFiled> {
        self.gate("regression")?;
        self.inner.regression(report)
    }
    fn reverted(&self, reverted: &Reverted) -> Result<RevertFiled> {
        self.gate("reverted")?;
        self.inner.reverted(reverted)
    }
    fn open_regressions(&self) -> Result<Vec<OpenRegression>> {
        self.gate("open_regressions")?;
        self.inner.open_regressions()
    }
    fn gate_regressions(&self, ticket: &TicketId) -> Result<Vec<OpenRegression>> {
        self.gate("gate_regressions")?;
        self.inner.gate_regressions(ticket)
    }
    fn audit(&self, report: &AuditReport) -> Result<ReportFiled> {
        self.gate("audit")?;
        self.inner.audit(report)
    }
    fn incomplete(&self, report: &IncompleteReport) -> Result<ReportFiled> {
        self.gate("incomplete")?;
        self.inner.incomplete(report)
    }
    fn find(&self, find: &ExplorationFind) -> Result<FindFiled> {
        self.gate("find")?;
        self.inner.find(find)
    }
    fn landed_commits(&self, commits: &[Commit]) -> Result<Vec<LandedCommit>> {
        self.gate("landed_commits")?;
        self.inner.landed_commits(commits)
    }
    fn tip_waiting(&self, waiting: &TipWaiting) -> Result<TipWaitingFiled> {
        self.gate("tip_waiting")?;
        self.inner.tip_waiting(waiting)
    }
    fn ticket(&self, id: &TicketId) -> Result<TicketDetail> {
        self.gate("ticket")?;
        self.inner.ticket(id)
    }
    fn tickets(&self, query: &TicketQuery) -> Result<Vec<Ticket>> {
        self.gate("tickets")?;
        self.inner.tickets(query)
    }
    fn batch(&self, request: &BatchRequest) -> Result<BatchReply> {
        self.gate("batch")?;
        self.inner.batch(request)
    }
    fn pause(&self, pause: &Pause) -> Result<()> {
        self.gate("pause")?;
        self.inner.pause(pause)
    }
    fn emergency(
        &self,
        change: &ignite_core::protocol::emergency::EmergencyChange,
    ) -> Result<Option<ignite_core::protocol::emergency::Emergency>> {
        self.gate("emergency")?;
        self.inner.emergency(change)
    }
    fn emergency_in_force(&self) -> Result<Option<ignite_core::protocol::emergency::Emergency>> {
        self.gate("emergency_in_force")?;
        self.inner.emergency_in_force()
    }
}
