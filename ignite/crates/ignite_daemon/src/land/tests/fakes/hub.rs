//! The landing tests' hub. Integration branch leases use the fake clock. The attribution
//! test sends regression requests through the real routes and an in-memory hub database.

use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use ignite_core::fakes::{FakeClock, FakeHub};
use ignite_core::ids::{Commit, Seq, TicketId};
use ignite_core::protocol::hub::{
    BaselineFailure, BaselineResolution, CachedResult, Claim, ComparisonReply, ComparisonRequest,
    FlakyReport, Landed, LandedCommit, LandedReply, LandingAttribution, LandingRegression,
    MachineFree, MetricsImport, NewResult, OpenRegression, OpenRegressions, ProtectionReply,
    ProtectionRequest, Record, RegressionAttribution, RegressionFiled, RegressionReport,
    Reservation, ResultKey, TicketBrief, TipClaim, TipClaimReply, TipUnclaimed, TipUnclaimedReply,
    TipVerified, Verdict, VerdictKey,
};
use ignite_core::protocol::tickets::{
    BatchReply, BatchRequest, FeedBatch, Lease, LeaseBusy, LeaseOp, LeaseReply, TicketDetail,
};
use ignite_core::time::Timestamp;
use ignite_core::tipround::{TipCandidate, TipCandidateUpdate};
use ignite_core::traits::{Clock, Error, Hub, Result};
use ignite_store::hub::landing_protection;
use ignite_store::hub::staging_comparisons::{self, Place};

pub type Unanswered = Box<dyn FnMut(&LeaseOp) -> bool + Send>;
pub type AcquireHook = Box<dyn Fn(&serde_json::Value) + Send>;

/// The fake hub, with leases that expire by the clock. `landed_down` makes only `POST /landed`
/// fail as an outage would.
pub type FleetAnswer = Box<dyn FnMut() -> BaselineResolution + Send>;

pub struct LeaseHub {
    pub hub: FakeHub,
    /// Answers no verdict, as the hub client of a cloud container does.
    pub verdicts_unread: AtomicBool,
    pub pending_stack: Mutex<Option<ignite_core::protocol::hub::StackReply>>,
    pub clock: Arc<FakeClock>,
    /// A real cloud client for the gate's regression read in proxy failure tests.
    pub gate_reader: Mutex<Option<crate::cloud_hub::CloudHub>>,
    /// Tests of the baseline attribution workflow can use the hub's real regression routes.
    pub regression_db: Mutex<Option<rusqlite::Connection>>,
    /// Where the hub keeps open regressions and comparisons for `comparisons`, which an older hub
    /// does not answer.
    pub comparison_db: Mutex<Option<rusqlite::Connection>>,
    /// The ticket the hub files for a broken build. With none the hub does not answer.
    pub broken_ticket: Mutex<Option<ignite_core::ids::TicketId>>,
    pub broken: Mutex<Vec<ignite_core::protocol::hub::BrokenBuildReport>>,
    /// Where the hub keeps lost and protected landings, which an older hub does not.
    pub protection_db: Mutex<Option<rusqlite::Connection>>,
    /// Every request about a protected landing, in order.
    pub protection_asks: Mutex<Vec<ProtectionRequest>>,
    pub leases: Mutex<HashMap<String, (String, Timestamp)>>,
    /// What each acquired lease's holder said about itself, in order.
    pub acquired: Mutex<Vec<serde_json::Value>>,
    /// The place in the queue that a busy lease answers a waiting landing with.
    pub position: Mutex<Option<u32>>,
    /// When a landing asked for a lease that another holder had, in order.
    pub waited: Mutex<Vec<Timestamp>>,
    /// Who left the queue for a lease without having got it, in order.
    pub left: Mutex<Vec<String>>,
    /// Who released a lease they held, in order.
    pub released: Mutex<Vec<String>>,
    /// Called with what the holder said of itself after each lease it acquires.
    pub acquire_hook: Mutex<Option<AcquireHook>>,
    /// Makes this the hub of a cloud session, which gives no usable answer to each lease
    /// operation for which this returns true.
    pub unanswered: Mutex<Option<Unanswered>>,
    pub landed_down: AtomicBool,
    /// When set, `POST /landed` answers with `Error::Conflict` carrying this message.
    pub landed_conflict: Mutex<Option<String>>,
    /// Tickets passed to `POST /landed`, in call order.
    pub landed_attempts: Mutex<Vec<TicketId>>,
    /// Makes the hub fail to record regressions confirmed during landing.
    pub landing_regression_down: AtomicBool,
    /// When set, resolve baseline failures like a cloud hub and retain the evidence it received.
    pub cloud_baselines: Mutex<Option<VecDeque<BaselineResolution>>>,
    pub baseline_reports: Mutex<Vec<BaselineFailure>>,
    /// Answers a landing that asks again about a request it waits for. Without it the fleet
    /// never answers.
    pub fleet_answer: Mutex<Option<FleetAnswer>>,
    /// Makes the hub ask for a verification at a commit `staging` has moved past, which a hub
    /// older than `BaselineFailure::superseded` answers as moved.
    pub verifies_superseded: AtomicBool,
    /// Makes only the read-only attribution status lookup time out.
    pub attribution_status_down: AtomicBool,
    /// Makes the next acquisition succeed and then, at once, hands the lease to another holder,
    /// as if it had expired and been taken over before the landing used it.
    pub steal_after_acquire: AtomicBool,
    /// The faster machine `POST /landing/move` names; `None` keeps every landing here.
    pub moves_to: Mutex<Option<ignite_core::protocol::hub::landing_move::MoveTarget>>,
    /// Makes only `GET /emergency` fail, as an outage or a hub that refuses the token would.
    pub emergency_down: AtomicBool,
    /// Proofs passed to `POST /regressions/restore`, in call order.
    pub restored: Mutex<Vec<ignite_core::protocol::hub::RegressionRestore>>,
    /// Queued conflict messages returned by `POST /regressions/restore`, in call order.
    pub restore_conflicts: Mutex<VecDeque<String>>,
}

impl LeaseHub {
    /// Answers each report of a broken build with `ticket`.
    pub fn file_broken_builds_as(&self, ticket: &str) {
        *self.broken_ticket.lock().unwrap() = Some(ticket.parse().unwrap());
    }

    /// The reports of broken builds so far.
    pub fn broken_builds(&self) -> Vec<ignite_core::protocol::hub::BrokenBuildReport> {
        self.broken.lock().unwrap().clone()
    }

    pub fn new(clock: Arc<FakeClock>) -> Self {
        Self {
            hub: FakeHub::default(),
            verdicts_unread: AtomicBool::new(false),
            pending_stack: Mutex::default(),
            clock,
            gate_reader: Mutex::default(),
            regression_db: Mutex::new(None),
            comparison_db: Mutex::default(),
            broken_ticket: Mutex::default(),
            broken: Mutex::default(),
            protection_db: Mutex::default(),
            protection_asks: Mutex::default(),
            leases: Mutex::new(HashMap::new()),
            acquired: Mutex::default(),
            position: Mutex::default(),
            waited: Mutex::default(),
            left: Mutex::default(),
            released: Mutex::default(),
            acquire_hook: Mutex::default(),
            unanswered: Mutex::default(),
            landed_down: AtomicBool::new(false),
            landed_conflict: Mutex::new(None),
            landed_attempts: Mutex::default(),
            landing_regression_down: AtomicBool::new(false),
            cloud_baselines: Mutex::new(None),
            baseline_reports: Mutex::default(),
            fleet_answer: Mutex::default(),
            verifies_superseded: AtomicBool::new(false),
            attribution_status_down: AtomicBool::new(false),
            steal_after_acquire: AtomicBool::new(false),
            moves_to: Mutex::new(None),
            emergency_down: AtomicBool::new(false),
            restored: Mutex::default(),
            restore_conflicts: Mutex::default(),
        }
    }

    fn regression_route<R: serde::de::DeserializeOwned>(
        &self,
        method: &str,
        path: &str,
        data: &impl serde::Serialize,
    ) -> Result<R> {
        let mut db = self.regression_db.lock().unwrap();
        let conn = db
            .as_mut()
            .ok_or_else(|| Error::NotFound("no regression routes in this test".to_owned()))?;
        let request = ignite_hub::routes::Request {
            method: method.to_owned(),
            path: path.to_owned(),
            query: Vec::new(),
            writer: Some(ignite_hub::auth::Writer {
                machine: "m-1".parse().unwrap(),
                actor: "ignite".to_owned(),
            }),
            body: serde_json::to_vec(data).unwrap(),
            headers: Vec::new(),
        };
        let response =
            ignite_hub::routes::checks::handle(conn, &request, self.clock.now()).unwrap();
        assert_eq!(
            response.status,
            200,
            "{}",
            String::from_utf8_lossy(&response.body)
        );
        Ok(serde_json::from_slice(&response.body).unwrap())
    }

    /// Calls `hook` with each lease payload acquired from now on.
    pub fn on_acquire(&self, hook: impl Fn(&serde_json::Value) + Send + 'static) {
        *self.acquire_hook.lock().unwrap() = Some(Box::new(hook));
    }

    /// Another machine tries once to take the lease `name`, and does `work` with it. Returns
    /// whether it got the lease.
    pub fn other_takes(&self, name: &str, work: impl FnOnce()) -> bool {
        let holder = "m-2:other".to_owned();
        let op = LeaseOp::Acquire {
            holder: holder.clone(),
            ttl_s: 180,
            payload: None,
            no_queue: true,
            lost: None,
        };
        if !matches!(self.lease(name, op).unwrap(), LeaseReply::Held(_)) {
            return false;
        }
        work();
        let release = LeaseOp::Release {
            holder,
            if_revision: None,
        };
        self.lease(name, release).unwrap();
        true
    }

    /// How many times a landing took the lease for its turn.
    pub fn turns_taken(&self) -> usize {
        let acquired = self.acquired.lock().unwrap();
        acquired.iter().filter(|said| said["turn"] == true).count()
    }

    pub fn holder(&self, name: &str) -> Option<String> {
        let leases = self.leases.lock().unwrap();
        let now = self.clock.now();
        leases
            .get(name)
            .filter(|(_, expires)| *expires > now)
            .map(|(holder, _)| holder.clone())
    }
}

impl Hub for LeaseHub {
    fn batch(&self, request: &BatchRequest) -> Result<BatchReply> {
        self.hub.batch(request)
    }

    fn stack(
        &self,
        req: &ignite_core::protocol::hub::StackRequest,
    ) -> Result<ignite_core::protocol::hub::StackReply> {
        let mut stack = self.pending_stack.lock().unwrap();
        let s = stack
            .as_mut()
            .ok_or_else(|| Error::Conflict("The parent was reverted".into()))?;
        if req.action == ignite_core::protocol::hub::StackAction::Pause {
            s.paused = true;
        }
        s.published = self
            .hub
            .landings()
            .iter()
            .find(|l| l.ticket == req.parent)
            .and_then(|l| l.work.commits.last().cloned());
        Ok(s.clone())
    }
    fn candidate_round(
        &self,
        command: &ignite_core::tipround::shared::Command,
    ) -> Result<ignite_core::tipround::shared::Reply> {
        if matches!(command, ignite_core::tipround::shared::Command::Train(_)) {
            return ignite_store::hub::candidate_round::apply_by(
                self.regression_db.lock().unwrap().as_mut().unwrap(),
                &"m-1".parse().unwrap(),
                command,
                self.clock.now(),
            )
            .map_err(|error| Error::Conflict(error.to_string()));
        }
        assert_eq!(command, &ignite_core::tipround::shared::Command::Recovery);
        if let Some(db) = self.regression_db.lock().unwrap().as_mut() {
            return ignite_store::hub::candidate_round::apply(db, command, self.clock.now())
                .map_err(|error| Error::Conflict(error.to_string()));
        }
        Ok(ignite_core::tipround::shared::Reply::default())
    }
    fn emergency(
        &self,
        change: &ignite_core::protocol::emergency::EmergencyChange,
    ) -> Result<Option<ignite_core::protocol::emergency::Emergency>> {
        self.hub.emergency(change)
    }
    fn emergency_in_force(&self) -> Result<Option<ignite_core::protocol::emergency::Emergency>> {
        if self.emergency_down.load(Ordering::SeqCst) {
            return Err(Error::Unreachable("emergency lookup timed out".to_owned()));
        }
        self.hub.emergency_in_force()
    }
    fn landing_move(
        &self,
        _ask: &ignite_core::protocol::hub::landing_move::LandingMove,
    ) -> Result<ignite_core::protocol::hub::landing_move::LandingMoveReply> {
        let to = self.moves_to.lock().unwrap().clone();
        Ok(ignite_core::protocol::hub::landing_move::LandingMoveReply {
            to,
            ..Default::default()
        })
    }
    fn audit(
        &self,
        report: &ignite_core::protocol::hub::AuditReport,
    ) -> Result<ignite_core::protocol::hub::ReportFiled> {
        self.hub.audit(report)
    }
    fn find(
        &self,
        find: &ignite_core::protocol::hub::ExplorationFind,
    ) -> Result<ignite_core::protocol::hub::FindFiled> {
        self.hub.find(find)
    }
    fn lookup(&self, keys: &[ResultKey]) -> Result<Vec<Option<CachedResult>>> {
        self.hub.lookup(keys)
    }
    fn store(&self, results: &[NewResult]) -> Result<()> {
        self.hub.store(results)
    }
    fn fleet_versions(&self) -> Result<ignite_core::protocol::fleet::FleetVersions> {
        self.hub.fleet_versions()
    }

    fn next(&self, free: &MachineFree) -> Result<Option<Reservation>> {
        self.hub.next(free)
    }
    fn claim(&self, claim: &Claim) -> Result<TicketBrief> {
        self.hub.claim(claim)
    }
    fn ticket(&self, id: &TicketId) -> Result<TicketDetail> {
        if let Some(db) = self.regression_db.lock().unwrap().as_ref()
            && let Some(detail) =
                ignite_store::hub::tickets::get(db, id.as_str(), false, false, self.clock.now())
                    .unwrap()
        {
            return Ok(detail);
        }
        self.hub.ticket(id)
    }
    fn pending_releases(
        &self,
        ask: &ignite_core::protocol::hub::release_queue::PendingReleasesAsk,
    ) -> Result<ignite_core::protocol::hub::release_queue::PendingReleases> {
        self.hub.pending_releases(ask)
    }
    fn release_settled(
        &self,
        settled: &ignite_core::protocol::hub::release_queue::ReleaseSettled,
    ) -> Result<()> {
        self.hub.release_settled(settled)
    }
    fn landed(&self, landed: &Landed) -> Result<LandedReply> {
        self.landed_attempts
            .lock()
            .unwrap()
            .push(landed.ticket.clone());
        if self.landed_down.load(Ordering::SeqCst) {
            return Err(Error::Unreachable("hub down".to_owned()));
        }
        if let Some(message) = self.landed_conflict.lock().unwrap().as_ref() {
            return Err(Error::Conflict(message.clone()));
        }
        self.hub.landed(landed)
    }
    fn lands_without_lease(&self) -> bool {
        self.unanswered.lock().unwrap().is_some()
    }
    fn lease(&self, name: &str, op: LeaseOp) -> Result<LeaseReply> {
        if let Some(unanswered) = self.unanswered.lock().unwrap().as_mut()
            && unanswered(&op)
        {
            return Err(Error::Unreachable("the hub answered 503".to_owned()));
        }
        let now = self.clock.now();
        let mut leases = self.leases.lock().unwrap();
        let live = leases
            .get(name)
            .filter(|(_, expires)| *expires > now)
            .cloned();
        match op {
            ref op @ (LeaseOp::Acquire {
                ref holder, ttl_s, ..
            }
            | LeaseOp::Renew {
                ref holder, ttl_s, ..
            }) => {
                let holder = holder.clone();
                if let Some((other, expires)) = live.filter(|(h, _)| *h != holder) {
                    self.waited.lock().unwrap().push(now);
                    return Ok(LeaseReply::Busy(LeaseBusy {
                        holder: Some(other),
                        expires_at: Some(expires),
                        position: *self.position.lock().unwrap(),
                        seq: None,
                        payload: self
                            .acquired
                            .lock()
                            .unwrap()
                            .last()
                            .cloned()
                            .unwrap_or_default(),
                    }));
                }
                #[allow(clippy::cast_precision_loss)]
                let expires_at = now.plus_seconds(ttl_s as f64);
                leases.insert(name.to_owned(), (holder.clone(), expires_at));
                if let LeaseOp::Acquire { payload, lost, .. } = op {
                    let mut said = payload.clone().unwrap_or_else(|| serde_json::json!({}));
                    said["lost"] = serde_json::json!(lost);
                    if let Some(hook) = self.acquire_hook.lock().unwrap().as_ref() {
                        hook(&said);
                    }
                    self.acquired.lock().unwrap().push(said);
                }
                if matches!(op, LeaseOp::Acquire { .. })
                    && self.steal_after_acquire.swap(false, Ordering::SeqCst)
                {
                    leases.insert("staging".to_owned(), ("thief".to_owned(), expires_at));
                }
                Ok(LeaseReply::Held(Lease {
                    name: name.to_owned(),
                    holder,
                    machine: String::new(),
                    expires_at,
                    payload: serde_json::Value::Null,
                    waiters: Vec::new(),
                }))
            }
            LeaseOp::Release { holder, .. } => {
                if live.is_some_and(|(h, _)| h == holder) {
                    leases.remove(name);
                    self.released.lock().unwrap().push(holder);
                } else {
                    self.left.lock().unwrap().push(holder);
                }
                Ok(LeaseReply::Busy(LeaseBusy {
                    holder: None,
                    expires_at: None,
                    position: None,
                    seq: None,
                    payload: serde_json::Value::Null,
                }))
            }
        }
    }
    fn feed(&self, since: Seq, wait_s: u32) -> Result<FeedBatch> {
        self.hub.feed(since, wait_s)
    }
    fn records(&self, batch: &[Record]) -> Result<()> {
        self.hub.records(batch)
    }
    fn metrics(&self, import: &MetricsImport) -> Result<()> {
        self.hub.metrics(import)
    }
    fn flaky(&self, report: &FlakyReport) -> Result<()> {
        self.hub.flaky(report)
    }
    fn tip_claim(&self, claim: &TipClaim) -> Result<TipClaimReply> {
        self.hub.tip_claim(claim)
    }
    fn tip_unclaimed(&self, ask: &TipUnclaimed) -> Result<TipUnclaimedReply> {
        self.hub.tip_unclaimed(ask)
    }
    fn tip_candidate(&self) -> Result<Option<TipCandidate>> {
        self.hub.tip_candidate()
    }
    fn update_tip_candidate(&self, update: &TipCandidateUpdate) -> Result<bool> {
        self.hub.update_tip_candidate(update)
    }
    fn tip_verified(&self, verified: &TipVerified) -> Result<()> {
        self.hub.tip_verified(verified)
    }
    fn regression(&self, report: &RegressionReport) -> Result<RegressionFiled> {
        self.hub.regression(report)
    }
    fn landing_regression(&self, failure: &LandingRegression) -> Result<RegressionFiled> {
        if self.landing_regression_down.load(Ordering::SeqCst) {
            return Err(Error::Unreachable("regression write timed out".to_owned()));
        }
        match self.regression_route("POST", "/regressions/landing", failure) {
            Err(Error::NotFound(_)) => self.regression(&failure.report),
            result => result,
        }
    }
    fn resolve_cloud_baseline(
        &self,
        evidence: Option<&BaselineFailure>,
    ) -> Result<Option<BaselineResolution>> {
        if let Some(ticket) = evidence.and_then(|asked| asked.waiting.clone()) {
            return Ok(Some(match self.fleet_answer.lock().unwrap().as_mut() {
                Some(answer) => answer(),
                None => BaselineResolution::Verification { ticket },
            }));
        }
        if let Some(replies) = self.cloud_baselines.lock().unwrap().as_mut() {
            // As the hub does, which files no repair at a commit that `staging` has moved past.
            let asks = matches!(
                replies.front(),
                Some(BaselineResolution::Verification { .. } | BaselineResolution::Moved { .. })
            ) && self.verifies_superseded.load(Ordering::SeqCst);
            if evidence.is_some_and(|sent| sent.superseded) && !asks {
                let tip = evidence.unwrap().baseline.clone();
                return Ok(Some(BaselineResolution::Moved { tip }));
            }
            self.baseline_reports
                .lock()
                .unwrap()
                .push(evidence.unwrap().clone());
            return Ok(Some(
                replies
                    .pop_front()
                    .expect("unexpected cloud baseline report"),
            ));
        }
        Ok(None)
    }
    fn broken_build(
        &self,
        report: &ignite_core::protocol::hub::BrokenBuildReport,
    ) -> Result<ignite_core::protocol::hub::BrokenBuildFiled> {
        self.broken.lock().unwrap().push(report.clone());
        let ticket = self.broken_ticket.lock().unwrap().clone();
        let ticket = ticket.ok_or_else(|| Error::NotFound("no answer".to_owned()))?;
        Ok(ignite_core::protocol::hub::BrokenBuildFiled { ticket })
    }
    fn comparisons(&self, request: &ComparisonRequest) -> Result<ComparisonReply> {
        let mut db = self.comparison_db.lock().unwrap();
        let conn = db
            .as_mut()
            .ok_or_else(|| Error::NotFound("no comparisons in this test".to_owned()))?;
        // A test that scripts the hub's answers to baseline reports is of a cloud landing.
        let place = match *self.cloud_baselines.lock().unwrap() {
            Some(_) => Place::Cloud,
            None => Place::Fleet,
        };
        Ok(staging_comparisons::answer(conn, place, request, self.clock.now()).unwrap())
    }
    fn landing_protection(&self, request: &ProtectionRequest) -> Result<ProtectionReply> {
        self.protection_asks.lock().unwrap().push(request.clone());
        let mut db = self.protection_db.lock().unwrap();
        let conn = db
            .as_mut()
            .ok_or_else(|| Error::NotFound("no protection in this test".to_owned()))?;
        Ok(landing_protection::answer(conn, request, self.clock.now()).unwrap())
    }
    fn next_landing_attribution(&self) -> Result<Option<LandingAttribution>> {
        self.regression_route("GET", "/regressions/landing", &())
    }
    fn landing_attribution_current(&self, pending: &LandingAttribution) -> Result<bool> {
        if self.attribution_status_down.load(Ordering::SeqCst) {
            return Err(Error::Unreachable(
                "attribution lookup timed out".to_owned(),
            ));
        }
        self.regression_route("POST", "/regressions/attribution/current", pending)
    }
    fn attribute_regression(&self, attribution: &RegressionAttribution) -> Result<()> {
        let _: serde_json::Value =
            self.regression_route("POST", "/regressions/attribution", attribution)?;
        Ok(())
    }
    fn gate_regressions(&self, ticket: &TicketId) -> Result<Vec<OpenRegression>> {
        match self.gate_reader.lock().unwrap().as_ref() {
            Some(cloud) => cloud.gate_regressions(ticket),
            None => self.open_regressions(),
        }
    }

    fn open_regressions(&self) -> Result<Vec<OpenRegression>> {
        match self.regression_route::<OpenRegressions>("GET", "/regressions/open", &()) {
            Err(Error::NotFound(_)) => self.hub.open_regressions(),
            reply => Ok(reply?.regressions),
        }
    }
    fn restore_regressions(
        &self,
        proof: &ignite_core::protocol::hub::RegressionRestore,
    ) -> Result<()> {
        if let Some(message) = self.restore_conflicts.lock().unwrap().pop_front() {
            return Err(Error::Conflict(message));
        }
        self.restored.lock().unwrap().push(proof.clone());
        let mut open = self.open_regressions()?;
        for key in &proof.passes {
            open.iter_mut()
                .find(|r| r.ticket == proof.ticket && r.check == key.check && r.off)
                .unwrap()
                .off = false;
        }
        self.hub.set_open_regressions(open);
        Ok(())
    }
    fn retire_regression(
        &self,
        retire: &ignite_core::protocol::hub::RegressionRetire,
    ) -> Result<ignite_core::protocol::hub::RegressionRetired> {
        self.hub.retire_regression(retire)
    }
    fn landed_commits(&self, commits: &[Commit]) -> Result<Vec<LandedCommit>> {
        self.hub.landed_commits(commits)
    }
    fn verdict(&self, key: &VerdictKey) -> Result<Option<Verdict>> {
        if self.verdicts_unread.load(Ordering::SeqCst) {
            return Ok(None);
        }
        self.hub.verdict(key)
    }
    fn store_verdict(&self, verdict: &Verdict) -> Result<()> {
        self.hub.store_verdict(verdict)
    }
}
