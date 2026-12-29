//! Only the hub can choose a cut. Staging supplies its integration history,
//! while the private ref supplies the tree that every verifier must build.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use ignite_core::config::Os;
use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::hub::{TipClaim, TipClaimReply};
use ignite_core::tipround::shared::train::{
    Action, Effect, Evidence, Lease, Mutation, Operation, Phase, Pin, Record, Request, Response,
    RoundOutcome, VERSION,
};
use ignite_core::tipround::shared::{Command, Reply};
use ignite_core::traits::{Error, Push, Result};
use serde::{Deserialize, Serialize};

use super::candidate::{self, Selected};
use super::coverage::Scope;
use super::round::require_running;
use super::{TipCheck, TipOutcome, TipVerifier, cache, meter};
use crate::server::Context;

mod adopt;
mod after;
mod already;
mod delivery;
mod discover;
mod early;
mod idle;
mod incomplete;
mod interim;
mod late;
mod lease;
mod partial;
mod portable;
mod propagate;
mod recheck;
mod refused;
mod relist;
mod select;
mod settle;
mod slices;
mod spent;
mod switched_off;
mod turn;
mod undo;
mod upload;
mod watch;
mod whole;
mod witnesses;
mod yields;

pub(super) use after::{TrainPollSchedule, oldest_first};
pub(super) use early::Searched;
pub(super) use idle::IdleBackoff;
use idle::RepairState;
use lease::VerifyNotice;
pub(crate) use lease::verifying;
pub(super) use lease::{Claim, train_moved};
pub(super) use propagate::CopyOverruns;
use propagate::staging_write_waits;
pub(super) use relist::distinct_keys;
use relist::relist;
pub(super) use spent::Spent;
pub(super) use whole::WholeListings;
pub(super) use witnesses::log_waiting;

/// The counter survives separate round processes. A lease fences its report to the hub.
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct ConflictStreak {
    pin: Pin,
    reason: String,
    rounds: u8,
}

impl TipVerifier {
    pub(super) fn note_train_conflict(
        &mut self,
        ctx: &Context,
        selected: &Selected,
        outcome: &Result<TipOutcome>,
    ) {
        let previous = self.train_conflicts.take();
        let had_conflicts = previous.is_some();
        if let (Some(pin), Some(attempt), Err(Error::Conflict(reason))) =
            (&selected.pin, &self.train, outcome)
            && !attempt.retrying_conflict
        {
            let rounds = previous
                .filter(|streak| streak.pin == *pin && streak.reason == *reason)
                .map_or(1, |streak| streak.rounds.saturating_add(1));
            self.train_conflicts = Some(ConflictStreak {
                pin: pin.clone(),
                reason: reason.clone(),
                rounds,
            });
            if rounds >= 3 {
                let report = attempt.claim.with_lease(ctx, |lease| {
                    send(
                        ctx,
                        Action::VerificationBlocked {
                            lease,
                            reason: reason.clone(),
                        },
                    )
                });
                match report {
                    Ok(_) => self.train_conflicts = None,
                    Err(error) => {
                        eprintln!("ignite: could not record the train verification block: {error}");
                    }
                }
            }
        }
        if had_conflicts || self.train_conflicts.is_some() {
            self.save(ctx);
        }
    }
}

fn reference(ctx: &Context) -> Result<&str> {
    ctx.config
        .repository
        .train
        .as_deref()
        .ok_or_else(|| Error::Invalid("the train has no configured ref".into()))
}

fn remote(ctx: &Context) -> Result<Option<Commit>> {
    match ctx.git.tip(reference(ctx)?) {
        Ok(head) => Ok(Some(head)),
        Err(Error::NotFound(_)) => Ok(None),
        Err(error) => Err(error),
    }
}

/// Use the authenticated shared route. A missing envelope is never a grant.
pub(crate) fn send(ctx: &Context, action: Action) -> Result<(Reply, Response)> {
    let mut reply = ctx.hub.candidate_round(&Command::Train(Box::new(Request {
        version: VERSION,
        action,
    })))?;
    let name = reference(ctx)?;
    let response = reply
        .train
        .take()
        .filter(|r| r.version == VERSION && r.reference == name)
        .ok_or_else(|| {
            Error::Conflict("the hub did not confirm the train ref and version".into())
        })?;
    Ok((reply, *response))
}

impl TipVerifier {
    /// Sends one canonical verifier's train round outcome to the hub. Reporting is best
    /// effort: an older hub may reject the new action, and a reporting failure must never
    /// replace the verifier's original result.
    pub(super) fn report_round(
        &self,
        ctx: &Context,
        selected: &Selected,
        started_at: ignite_core::time::Timestamp,
        tally: &meter::Tally,
        result: &Result<TipOutcome>,
    ) {
        let (Some(pin), None, Some(platform)) = (
            &selected.pin,
            &selected.recovery,
            self.canonical_platform(ctx),
        ) else {
            return;
        };
        let round = RoundOutcome {
            pin: pin.clone(),
            platform,
            started_at,
            ended_at: ctx.clock.now(),
            ran: tally.ran,
            cached: tally.cached,
            verdicts: tally.train_verdicts,
            error: result.as_ref().err().map(ToString::to_string),
            waiting: match result {
                Ok(TipOutcome::Waiting { checks, .. }) => {
                    Some(super::machines::waiting_summary(checks))
                }
                _ => None,
            },
        };
        if let Err(error) = send(ctx, Action::Round(round)) {
            eprintln!("ignite: could not report train verification round: {error}");
        }
    }
}

fn claim(ctx: &Context, pin: &Pin, operation: Operation) -> Result<(Lease, Response)> {
    let (_, mut response) = send(
        ctx,
        Action::Claim {
            pin: pin.clone(),
            operation,
        },
    )?;
    let lease = response
        .lease
        .take()
        .filter(|lease| lease.pin == *pin && lease.writer == ctx.machine)
        .ok_or_else(|| Error::Conflict("the hub did not grant the requested train lease".into()))?;
    Ok((lease, response))
}

impl TipVerifier {
    /// A direct caller supplies only a SHA. A queued verb instead carries the
    /// original selection and must never reselect it under a later generation.
    pub(super) fn select_tip(&self, ctx: &Context, tip: &Commit) -> Result<Selected> {
        if ctx.config.effective_train().is_none() {
            return Ok(Selected {
                commit: tip.clone(),
                descendant: None,
                pin: None,
                recovery: None,
                portable: false,
            });
        }
        let selected = match self.canonical_platform(ctx) {
            Some(platform) => {
                let staging = ctx.git.tip(&ctx.config.repository.staging)?;
                self.train_candidate_with_idle(ctx, platform, &staging, false)?
                    .or_else(|| self.portable_candidate(ctx))
            }
            None => self.next_candidate(ctx)?,
        };
        selected
            .filter(|s| s.commit == *tip)
            .ok_or_else(|| Error::Conflict(format!("the train did not select {tip}")))
    }

    pub(super) fn train_candidate(
        &self,
        ctx: &Context,
        platform: Os,
        staging: &Commit,
    ) -> Result<Option<Selected>> {
        self.train_candidate_with_idle(ctx, platform, staging, true)
    }

    fn train_candidate_with_idle(
        &self,
        ctx: &Context,
        platform: Os,
        staging: &Commit,
        respect_idle: bool,
    ) -> Result<Option<Selected>> {
        let master = ctx.git.tip(&ctx.config.repository.master)?;
        let history = if &master == staging {
            Vec::new()
        } else {
            self.work.candidate_history(ctx, &master, staging)?
        };
        if !ctx.git.is_ancestor(&master, staging)? {
            let (_, response) = send(
                ctx,
                Action::Diverged {
                    master,
                    staging: staging.clone(),
                    history,
                },
            )?;
            let active = response
                .status
                .active
                .ok_or_else(|| Error::Conflict("staging does not contain master".into()))?;
            if !ctx.git.is_ancestor(&active.cut, staging)? {
                return Err(Error::Conflict("staging lost the shipped cut".into()));
            }
            return Ok(response
                .recovery
                .map(|operation| Selected::train(active.pin, Some(operation))));
        }

        // Poll again after creating the ref. Only the hub can say whether
        // this platform has already completed the generation it now sees.
        let poll = |observed: &Option<Commit>| {
            send(
                ctx,
                Action::Poll {
                    platform,
                    master: master.clone(),
                    staging: staging.clone(),
                    history: history.clone(),
                    remote: observed.clone(),
                },
            )
        };
        let mut observed = remote(ctx)?;
        let (mut reply, mut response) = poll(&observed)?;
        if let Some(record) = &response.status.active
            && record.phase == Phase::Preparing
        {
            super::work::check_cut(ctx, &response, &master, &history)?;
            self.require_machine_on()?;
            observed = Some(prepare(ctx, &record.pin)?);
            (reply, response) = poll(&observed)?;
        }
        let Some(record) = &response.status.active else {
            return Ok(self.sweep_target(ctx, &master));
        };
        if let Some(effect) = response.effect.as_ref().filter(|e| e.repair.is_some()) {
            settle_repair(ctx, record, effect, &response, observed)?;
            return Ok(None);
        }
        // The train waits for the original checks of a landing it could not exclude. A write to
        // `staging` does not change the train, so it comes after them.
        if response.status.rollback.is_none()
            && (response.recovery.is_none() || staging_write_waits(&response))
            && let Some(operation) = record.owes_recheck(platform)
        {
            return Ok(Some(Selected::train(record.pin.clone(), Some(operation))));
        }
        // The staging copy of a repair, or the staging revert of a landing the train already
        // undid, does not change the train, so it waits until this platform has nothing to
        // verify at the head (see `propagate`).
        if !(staging_write_waits(&response)
            && self.verification_wanted(ctx, &reply, &response, respect_idle))
            && let Some(operation) = response.recovery
        {
            return Ok(Some(Selected::train(record.pin.clone(), Some(operation))));
        }
        // A repair or staging adaptation is written by a worker, not a verifier, so the sweep
        // may use the time.
        match (record.phase, &response.status.rollback) {
            (Phase::Verifying, None) => {}
            (Phase::Repairing | Phase::Reconciling, None) => {
                return Ok(self.sweep_target(ctx, &master));
            }
            _ => return Ok(None),
        }
        // An exclusion that conflicted at this head holds verification until every platform has
        // run the original checks again, and then, unless they pass, until its owner resolves it. Verifying would only be refused, so the sweep may use the time.
        if record
            .exclusion_conflict
            .as_ref()
            .is_some_and(|c| c.head == record.pin.head)
        {
            return Ok(self.sweep_target(ctx, &master));
        }
        super::work::check_cut(ctx, &response, &master, &history)?;
        let pin = &record.pin;
        if observed.as_ref() != Some(&pin.head) {
            return Err(Error::Conflict(format!(
                "the train ref is not at {}",
                pin.head
            )));
        }
        let selected = reply
            .selected
            .filter(|_| !respect_idle || !self.train_idle_for(record, &response, ctx.clock.now()));
        Ok(self.verify_or_sweep(ctx, selected, pin, &master))
    }

    pub(super) fn claim_train(&mut self, ctx: &Context, selected: &Selected) -> Result<()> {
        match (&selected.pin, ctx.config.effective_train()) {
            (None, None) => Ok(()),
            (Some(pin), Some(_)) if pin.head == selected.commit => {
                let platform = self.canonical_platform(ctx).ok_or_else(|| {
                    Error::Conflict("this host is not a canonical train verifier".into())
                })?;
                if remote(ctx)?.as_ref() != Some(&pin.head) {
                    return Err(Error::Conflict(
                        "the train ref moved before verification".into(),
                    ));
                }
                let (lease, response) = claim(ctx, pin, Operation::Verify(platform))?;
                let notice = self.saved.as_ref().and_then(|saved| {
                    let handle = crate::steps::current()?.handle()?;
                    Some(VerifyNotice {
                        db: saved.conn.clone(),
                        handle,
                    })
                });
                if let Some(notice) = &notice {
                    notice.publish(lease.expires_at);
                }
                let record = response
                    .status
                    .active
                    .as_ref()
                    .filter(|r| r.pin == *pin && r.phase == Phase::Verifying)
                    .ok_or_else(|| Error::Conflict("the train generation changed".into()))?;
                let base = &record.expected_master;
                let deadline = ignite_core::tipround::shared::train::deadline(
                    record,
                    ctx.config.train.deadline_minutes,
                );
                let attempt = self.train.insert(Attempt {
                    base: base.clone(),
                    retrying_conflict: record.verification_blocks.contains_key(&platform),
                    progress: None,
                    resumed: false,
                    stopped: std::collections::BTreeSet::new(),
                    rechecks: vec![],
                    obligations: HashSet::new(),
                    earlier_failures: HashSet::new(),
                    switched_off: HashSet::new(),
                    tickets: HashSet::new(),
                    claim: Arc::new(Claim::new(lease, notice)),
                    relisted: false,
                    deadline,
                    estimates: HashMap::new(),
                    estimated_seconds: 0.0,
                    partial: Arc::default(),
                    repair_state: RepairState::from_response(record, &response),
                    initial_verdicts: 0,
                });
                // Reserve the retry before fetching. A fetch conflict still ends a claimed round.
                ctx.git.fetch_commit(&pin.head)?;
                let history = self.work.candidate_history(ctx, base, &record.cut)?;
                super::work::check_cut(ctx, &response, base, &history)?;
                if !ctx.git.is_ancestor(&record.cut, &pin.head)? {
                    return Err(Error::Conflict("the train head lost its cut".into()));
                }
                let policy_hash = response.policy_hash.ok_or_else(|| {
                    Error::Conflict("the train has no confirmed verification policy".into())
                })?;
                let saved = response
                    .evidence
                    .into_iter()
                    .find(|e| e.platform == platform);
                let resumed = saved.is_some();
                let evidence = saved.unwrap_or_else(|| empty_evidence(pin, platform, &policy_hash));
                if evidence.pin != *pin || evidence.policy_hash != policy_hash {
                    return Err(Error::Conflict("stale train evidence".into()));
                }
                attempt.partial.begin(policy_hash);
                attempt.initial_verdicts = evidence.passed.len() + evidence.failed.len();
                attempt.stopped = evidence
                    .listing_failures
                    .iter()
                    .filter(|(_, failure)| failure.repeated)
                    .map(|(name, _)| name.family().to_owned())
                    .collect();
                attempt.progress = Some(evidence);
                attempt.resumed = resumed;
                attempt.rechecks = response.rechecks;
                attempt.obligations = response.obligations.into_iter().collect();
                attempt.earlier_failures = response.earlier_failures.into_iter().collect();
                attempt.switched_off = response.switched_off.into_iter().collect();
                attempt.tickets = response
                    .groups
                    .iter()
                    .flat_map(|group| group.tickets.iter().map(|(ticket, _)| ticket.clone()))
                    .collect();
                Ok(())
            }
            _ => Err(Error::Conflict(
                "the train policy changed before verification".into(),
            )),
        }
    }

    pub(super) fn verifier_command(&self, ctx: &Context, request: Command) -> Result<Reply> {
        match &self.train {
            None => ctx.hub.candidate_round(&request),
            Some(attempt) => attempt.claim.with_lease(ctx, |lease| {
                Ok(send(
                    ctx,
                    Action::Verify {
                        lease,
                        request: Box::new(request),
                    },
                )?
                .0)
            }),
        }
    }

    pub(super) fn claim_batch(
        &self,
        ctx: &Context,
        claim: TipClaim,
        next: Option<u32>,
    ) -> Result<TipClaimReply> {
        match &self.train {
            None if next.is_some() => {
                Err(Error::Invalid("a batch pair needs a train lease".into()))
            }
            None => ctx.hub.tip_claim(&claim),
            Some(attempt) => attempt.claim.with_lease(ctx, |lease| {
                let action = match next {
                    Some(next) => Action::BatchPair { lease, claim, next },
                    None => Action::Batch { lease, claim },
                };
                send(ctx, action)?
                    .1
                    .batch
                    .ok_or_else(|| Error::Conflict("missing train batch decision".into()))
            }),
        }
    }
}

impl TipVerifier {
    /// A repair can replace the pin, or another writer take over the lease, while an
    /// attribution search runs for hours. Stop before the next probe once the hub refuses.
    pub(super) fn require_train_lease(&self, ctx: &Context) -> Result<()> {
        let held = self.train.as_ref().map(|a| &*a.claim);
        match held.or(self.recovery.as_deref()) {
            Some(claim) => claim.require_held(ctx),
            None => Ok(()),
        }
    }
}

/// The journal grants a push only on the first committed intent. If either
/// reply was lost, even the original writer can only read and report the ref.
/// Reports the train ref once an unfinished push of a repair has moved it. A worker can disappear
/// after the remote accepts its repair. A canonical host can take over the expired lease to report
/// the ref, but even the original worker must never repeat the push. The one exception is an
/// adaptation that this machine itself was applying to the train (see [`adopt::resume`]).
fn settle_repair(
    ctx: &Context,
    record: &Record,
    effect: &Effect,
    response: &Response,
    observed: Option<Commit>,
) -> Result<()> {
    if response.status.rollback.is_none() && effect.intent.lease.expires_at > ctx.clock.now() {
        return Ok(());
    }
    if observed.as_ref() == Some(&effect.intent.target) {
        let (lease, _) = claim(ctx, &record.pin, effect.intent.operation.clone())?;
        send(
            ctx,
            Action::Observed {
                lease,
                effect: effect.intent.id(),
                remote: observed,
            },
        )?;
    } else if observed.as_ref() == Some(&record.pin.head) {
        adopt::resume(ctx, record, effect)?;
    }
    Ok(())
}

fn prepare(ctx: &Context, pin: &Pin) -> Result<Commit> {
    let (lease, response) = claim(ctx, pin, Operation::Cut)?;
    let mut failure = None;
    let effect = if let Some(saved) = response.effect {
        saved.intent.id()
    } else {
        let mutation = Mutation {
            lease: lease.clone(),
            operation: Operation::Cut,
            expected_ref: remote(ctx)?,
            target: pin.head.clone(),
        };
        super::candidate::require_current_policy(ctx)?;
        let (_, grant) = send(ctx, Action::Intent(mutation.clone()))?;
        if grant.push_authorized && mutation.expected_ref.as_ref() != Some(&pin.head) {
            failure = match ctx.git.replace_observed(
                &ctx.repo,
                &pin.head,
                reference(ctx)?,
                mutation.expected_ref.as_ref(),
            ) {
                Ok(Push::Pushed { .. }) => None,
                Ok(Push::Rejected { reason }) => Some(Error::Conflict(reason)),
                Err(error) => Some(error),
            };
        }
        mutation.id()
    };
    let observed = remote(ctx)?;
    let matched = observed.as_ref() == Some(&pin.head);
    send(
        ctx,
        Action::Observed {
            lease,
            effect,
            remote: observed,
        },
    )?;
    if !matched {
        return Err(failure.unwrap_or_else(|| {
            Error::Conflict(format!(
                "the train ref has not reached the recorded cut {}",
                pin.head
            ))
        }));
    }
    Ok(pin.head.clone())
}

pub(super) struct Attempt {
    base: Commit,
    retrying_conflict: bool,
    progress: Option<Evidence>,
    /// Whether an earlier round of this generation already reported evidence from this
    /// platform.
    resumed: bool,
    stopped: std::collections::BTreeSet<String>,
    rechecks: Vec<ignite_core::protocol::hub::ResultKey>,
    /// The checks that were obligations of this platform in an earlier generation of the train.
    obligations: HashSet<CheckName>,
    /// The checks of `obligations` that failed on this platform in an earlier generation.
    earlier_failures: HashSet<CheckName>,
    /// The checks upkeep switched off for this train, which its listing leaves out.
    switched_off: HashSet<CheckName>,
    /// The tickets whose landings the train carries. A check whose open regression one of them
    /// fixes is an obligation.
    tickets: HashSet<ignite_core::ids::TicketId>,
    claim: Arc<Claim>,
    /// This attempt's listing replaced obligations the hub recorded earlier for this head.
    relisted: bool,
    /// When the train should have promoted, from `[train] deadline_minutes` and its cut.
    deadline: Option<ignite_core::time::Timestamp>,
    /// The estimated billions of each check the selection required, and the roster wall seconds
    /// estimated for the checks this round ran (see `spent`).
    estimates: HashMap<CheckName, f64>,
    estimated_seconds: f64,
    /// What the round has gathered to post before it ends.
    partial: Arc<partial::Sink>,
    /// The generation's repair state when claimed, refreshed after uploading evidence.
    repair_state: RepairState,
    /// How many verdicts the generation's evidence already held when this round claimed it.
    initial_verdicts: usize,
}

impl Attempt {
    /// Gathers the passes of a finished batch to post before the round ends.
    pub(super) fn passed(
        &self,
        keys: impl IntoIterator<Item = ignite_core::protocol::hub::ResultKey>,
    ) {
        self.partial.passed(keys);
    }

    /// The `master` commit the train's range starts after.
    pub(super) fn base(&self) -> &Commit {
        &self.base
    }

    /// A repair can change the input hash. Rerun the same check on the
    /// original platform even if the new inputs have a cached pass.
    fn require_rechecks(&self, checks: &mut [TipCheck]) {
        for check in checks {
            if self
                .rechecks
                .iter()
                .any(|k| k.check == check.check && k.platform == check.key.platform)
            {
                check.reuse = false;
            }
        }
    }

    pub(super) fn check_base(&self, master: &Commit) -> Result<()> {
        if master != &self.base {
            return Err(Error::Conflict("master moved outside the train".into()));
        }
        Ok(())
    }
}

impl TipVerifier {
    /// The hub retains the full inventory and exact verdicts across attempts.
    /// A host finishing its own checks never promotes or selects a prefix.
    pub(super) fn verify_train(
        &mut self,
        ctx: &Context,
        base: &Commit,
        tip: &Commit,
        scope: &Scope<'_>,
        tally: &mut meter::Tally,
    ) -> Result<TipOutcome> {
        let attempt = self.train.as_mut().expect("claimed train");
        let claim = attempt.claim.clone();
        let sink = attempt.partial.clone();
        let mut evidence = attempt.progress.take().expect("one slice per attempt");
        tally.train_verdicts = evidence.passed.len() + evidence.failed.len();
        self.listed.clear();
        self.own_outputs.clear();
        // Listing and fresh rechecks can take longer than the lease, before
        // any family worker has a batch to renew.
        let waiting = partial::posting(ctx, &claim, &sink, || {
            claim.renewing(ctx, self.renew_every, || {
                self.collect_train(ctx, base, scope, &mut evidence, tally)
            })
        })?;
        require_running()?;
        self.require_machine_on()?;
        candidate::require_current_policy(ctx)?;
        let verdicts = evidence.passed.len() + evidence.failed.len();
        let platform = evidence.platform;
        let failed: Vec<_> = evidence
            .failed
            .iter()
            .map(|key| key.check.clone())
            .collect();
        let build = evidence
            .failed
            .iter()
            .find(|key| self.round_builds.iter().any(|c| c.key == **key))
            .cloned();
        let sent = refused::Sent::of(&evidence);
        let refusal = |error: Error| {
            if refused::evidence_refused(&error) && !claim.is_lost() {
                refused::report(ctx, &self.host, &sent, &error);
            }
            error
        };
        let posting = ctx.clock.now();
        let relisted = self.train.as_ref().is_some_and(|attempt| attempt.relisted);
        if let Some(build) = build {
            let pin = evidence.pin.clone();
            let (_, response) = claim.with_lease(ctx, |lease| {
                send(
                    ctx,
                    Action::BrokenBuild {
                        lease,
                        evidence,
                        build,
                        relisted,
                    },
                )
                .map_err(refusal)
            })?;
            if let Some(record) = response.status.active.as_ref().filter(|r| r.pin == pin)
                && let Some(attempt) = self.train.as_mut()
            {
                attempt.repair_state.update_from_record(record);
            }
            tally.phases.since(ctx, "posting", posting);
            tally.train_verdicts = verdicts;
            return Ok(TipOutcome::Failed {
                checks: failed,
                promoted: None,
            });
        }
        let pin = evidence.pin.clone();
        let upload = upload::Upload { evidence, relisted };
        let response = upload::deliver(ctx, &claim, &upload).map_err(refusal)?;
        if let Some(record) = response.status.active.as_ref().filter(|r| r.pin == pin)
            && let Some(attempt) = self.train.as_mut()
        {
            attempt.repair_state.update_from_record(record);
        }
        tally.phases.since(ctx, "posting", posting);
        if !response.refused.is_empty() {
            eprintln!(
                "ignite: the hub kept the train evidence without some checks: {}",
                response.refused.join("; ")
            );
        }
        tally.train_verdicts = verdicts;
        if !waiting.is_empty() {
            self.request(
                ctx,
                Command::Finished {
                    commit: tip.clone(),
                    platform,
                    broken_build: false,
                },
            )?;
            return Ok(TipOutcome::Waiting {
                checks: waiting,
                unrunnable: vec![],
            });
        }
        if failed.is_empty() {
            Ok(TipOutcome::TrainChecked)
        } else {
            Ok(TipOutcome::Failed {
                checks: failed,
                promoted: None,
            })
        }
    }

    fn collect_train(
        &mut self,
        ctx: &Context,
        base: &Commit,
        scope: &Scope<'_>,
        evidence: &mut Evidence,
        tally: &mut meter::Tally,
    ) -> Result<Vec<CheckName>> {
        let tip = &evidence.pin.head.clone();
        let started = ctx.clock.now();
        self.leave_to_sweep(evidence);
        let discover::Discovered { mut listing, early } =
            self.discover_train(ctx, base, evidence)?;
        require_running()?;
        listing.train_platform(ctx, evidence.platform);
        let waited = self.drop_witnesses(evidence, &mut listing.dropped_witnesses);
        let repairs = listing.require_repairs(ctx, tip, self)?;
        let attempt = self.train.as_ref().expect("claimed train");
        attempt.require_rechecks(&mut listing.checks);
        attempt.leave_out_switched_off(&mut listing);
        listing.checks = distinct_keys(std::mem::take(&mut listing.checks));
        self.record_preflight(ctx, &listing);
        self.record_listing(&listing);
        let (checks, unlisted) = scope.this_round(
            ctx,
            listing.checks,
            listing.unlisted,
            &listing.defer_platforms,
        );
        tally.phases.since(ctx, "listing", started);
        let waiting: Vec<_> = unlisted.iter().map(|u| u.name.clone()).collect();
        if checks.iter().any(|c| !c.runnable || c.check != c.key.check) {
            return Err(Error::Conflict(
                "a required train check has no local listing".into(),
            ));
        }
        self.record_missing(
            ctx,
            tip,
            evidence,
            &unlisted,
            &listing.repeated_listings,
            waited,
        );
        let selecting = ctx.clock.now();
        let checks = self.select_train(ctx, base, evidence, checks);
        let checks = relist(
            evidence,
            checks,
            self.train.as_mut().expect("claimed train"),
        );
        tally.phases.since(ctx, "selecting", selecting);
        // Only the obligations are looked up, after the selection: past its deadline a train
        // defers more than nine in ten listed checks (313,866 of 339,183 on train 7), and their
        // cached results would never be read. Neither are those of obligations that already have
        // a verdict in the generation's evidence.
        let looking = ctx.clock.now();
        let cached = cache::lookup_except(ctx, &checks, &slices::settled_keys(evidence))?;
        tally.phases.since(ctx, "cache lookups", looking);
        self.verify_slices(
            ctx,
            slices::Slices {
                base,
                tip,
                checks,
                cached,
                repairs: &repairs,
                unlisted: waiting,
                early,
            },
            evidence,
            tally,
        )
    }
}

fn empty_evidence(pin: &Pin, platform: Os, policy_hash: &ignite_core::ids::InputHash) -> Evidence {
    Evidence {
        pin: pin.clone(),
        platform,
        policy_hash: policy_hash.clone(),
        listing_complete: false,
        required: Vec::new(),
        passed: Vec::new(),
        failed: Vec::new(),
        dropped_witnesses: Vec::new(),
        deferred: Vec::new(),
        incomplete: Vec::new(),
        failed_listings: Vec::new(),
        listing_failures: std::collections::BTreeMap::new(),
    }
}
