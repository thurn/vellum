//! Only the hub can choose a cut. Staging supplies its integration history,
//! while the private ref supplies the tree that every verifier must build.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use ignite_core::config::Os;
use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{CachedResult, TipClaim, TipClaimReply};
use ignite_core::tipround::shared::train::{
    Action, Evidence, Lease, Mutation, Operation, Phase, Pin, Request, Response, RoundOutcome,
    VERSION,
};
use ignite_core::tipround::shared::{Command, Reply};
use ignite_core::traits::{Error, Push, Result};
use serde::{Deserialize, Serialize};

use super::candidate::{self, Selected};
use super::coverage::{Required, Scope};
use super::families::RunPhase;
use super::round::require_running;
use super::verify::count;
use super::{ListingPhase, TipCheck, TipOutcome, TipVerifier, meter};
use crate::server::Context;

mod after;
mod delivery;
mod incomplete;
mod interim;
mod lease;
mod portable;
mod propagate;
mod refused;
mod select;
mod spent;
mod switched_off;
mod undo;
mod upload;
mod witnesses;

pub(super) use after::oldest_first;
pub(super) use lease::Claim;
use lease::VerifyNotice;
pub(crate) use lease::verifying;
pub(super) use spent::Spent;
pub(super) use witnesses::log_waiting;

/// A check switched off, or an Ignite deployed during the train that lists a family differently,
/// can drop a key the hub recorded for this head or change its input hash. Refusing the round
/// then left the platform unable to report again on this head, so the train stalled with no
/// failure and no alert. Report the current listing instead: the hub replaces the obligations
/// but keeps every verdict that is still required, and refuses to drop a failed check.
/// Keeps the first of each result key. A family can list the same check twice with the same
/// inputs, as `oracle` did when a card file and a shared library both held a scenario of the
/// same name. That is one obligation, and the hub refuses evidence that names a check twice.
pub(super) fn distinct_keys(checks: Vec<TipCheck>) -> Vec<TipCheck> {
    let mut seen = HashSet::new();
    checks
        .into_iter()
        .filter(|check| seen.insert(check.key.clone()))
        .collect()
}

/// Returns the checks to verify: the listing without a check whose failure the relisting kept.
fn relist(
    evidence: &mut Evidence,
    checks: Vec<TipCheck>,
    cached: Vec<Option<CachedResult>>,
    attempt: &mut Attempt,
) -> (Vec<TipCheck>, Vec<Option<CachedResult>>) {
    let listed: HashSet<_> = checks.iter().map(|c| &c.key).collect();
    let missing: Vec<_> = evidence
        .required
        .iter()
        .filter(|key| !listed.contains(key))
        .collect();
    if missing.is_empty() {
        evidence.required = checks.iter().map(|c| c.key.clone()).collect();
        return (checks, cached);
    }
    let examples: Vec<_> = missing
        .iter()
        .take(5)
        .map(|key| format!("{} {}", key.check, &key.hash.as_str()[..10]))
        .collect();
    eprintln!(
        "ignite: train {} generation {} on {}: {} recorded obligations are no longer listed \
         ({}); reporting the new listing",
        evidence.pin.train.0,
        evidence.pin.generation,
        evidence.platform,
        missing.len(),
        examples.join(", "),
    );
    evidence.passed.retain(|key| listed.contains(key));
    attempt.relisted = true;
    // A failed check stays an obligation even after it is no longer listed, so a relisting
    // never clears a failure that holds the train.
    let unlisted_failures: Vec<_> = evidence
        .failed
        .iter()
        .filter(|key| !listed.contains(key))
        .cloned()
        .collect();
    // A failed check listed again under a new input hash is still that failure. Listing both keys
    // named the check twice, which the hub refuses, so every later round on the head was refused.
    // The failed key stays and the rehashed one is neither required nor run.
    let held: HashSet<_> = unlisted_failures
        .iter()
        .map(|key| (key.check.clone(), key.platform))
        .collect();
    let (checks, cached): (Vec<_>, Vec<_>) = checks
        .into_iter()
        .zip(cached)
        .filter(|(c, _)| !held.contains(&(c.key.check.clone(), c.key.platform)))
        .unzip();
    evidence.required = checks.iter().map(|c| c.key.clone()).collect();
    evidence.required.extend(unlisted_failures);
    (checks, cached)
}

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
                green: false,
            });
        }
        self.next_candidate(ctx)?
            .filter(|s| s.commit == *tip)
            .ok_or_else(|| Error::Conflict(format!("the train did not select {tip}")))
    }

    pub(super) fn train_candidate(
        &self,
        ctx: &Context,
        platform: Os,
        staging: &Commit,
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
            return Ok(self.green_or_sweep(ctx, &master));
        };
        // A worker can disappear after the remote accepts its repair. A
        // canonical host can take over the expired lease to report the ref,
        // but even the original worker must never repeat the push.
        if let Some(effect) = response.effect.as_ref().filter(|e| e.repair.is_some()) {
            if observed.as_ref() == Some(&effect.intent.target)
                && (response.status.rollback.is_some()
                    || effect.intent.lease.expires_at <= ctx.clock.now())
            {
                let (lease, _) = claim(ctx, &record.pin, effect.intent.operation.clone())?;
                send(
                    ctx,
                    Action::Observed {
                        lease,
                        effect: effect.intent.id(),
                        remote: observed,
                    },
                )?;
            }
            return Ok(None);
        }
        if let Some(operation) = response.recovery {
            return Ok(Some(Selected::train(record.pin.clone(), Some(operation))));
        }
        // A repair is written by a worker, not a verifier, so the sweep may use the time.
        match (record.phase, &response.status.rollback) {
            (Phase::Verifying, None) => {}
            (Phase::Repairing, None) => return Ok(self.green_or_sweep(ctx, &master)),
            _ => return Ok(None),
        }
        super::work::check_cut(ctx, &response, &master, &history)?;
        let pin = &record.pin;
        if observed.as_ref() != Some(&pin.head) {
            return Err(Error::Conflict(format!(
                "the train ref is not at {}",
                pin.head
            )));
        }
        Ok(self.verify_or_sweep(ctx, reply.selected, pin, &master))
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
                let evidence = saved.unwrap_or_else(|| Evidence {
                    pin: pin.clone(),
                    platform,
                    policy_hash: policy_hash.clone(),
                    listing_complete: false,
                    required: vec![],
                    passed: vec![],
                    failed: vec![],
                    dropped_witnesses: vec![],
                    deferred: Vec::new(),
                    incomplete: Vec::new(),
                });
                if evidence.pin != *pin || evidence.policy_hash != policy_hash {
                    return Err(Error::Conflict("stale train evidence".into()));
                }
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

    pub(super) fn claim_batch(&self, ctx: &Context, claim: TipClaim) -> Result<TipClaimReply> {
        match &self.train {
            None => ctx.hub.tip_claim(&claim),
            Some(attempt) => attempt.claim.with_lease(ctx, |lease| {
                send(ctx, Action::Batch { lease, claim })?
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
}

impl Attempt {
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
        let mut evidence = attempt.progress.take().expect("one slice per attempt");
        tally.train_verdicts = evidence.passed.len() + evidence.failed.len();
        self.listed.clear();
        self.own_outputs.clear();
        // Listing and fresh rechecks can take longer than the lease, before
        // any family worker has a batch to renew.
        let waiting = claim.renewing(ctx, self.renew_every, || {
            self.collect_train(ctx, base, scope, &mut evidence, tally)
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
        if let Some(build) = build {
            claim.with_lease(ctx, |lease| {
                send(
                    ctx,
                    Action::BrokenBuild {
                        lease,
                        evidence,
                        build,
                    },
                )
                .map_err(refusal)
            })?;
            tally.train_verdicts = verdicts;
            return Ok(TipOutcome::Failed {
                checks: failed,
                promoted: None,
            });
        }
        let relisted = self.train.as_ref().is_some_and(|attempt| attempt.relisted);
        let upload = upload::Upload { evidence, relisted };
        let response = upload::deliver(ctx, &claim, &upload).map_err(refusal)?;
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
        let mut listing = self.candidate_checks(ctx, tip, ListingPhase::All)?;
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
        let Required {
            checks,
            cached,
            unlisted,
            ..
        } = scope.required(
            ctx,
            listing.checks,
            listing.unlisted,
            &listing.defer_platforms,
        )?;
        let mut waiting: Vec<_> = unlisted.iter().map(|u| u.name.clone()).collect();
        if checks.iter().any(|c| !c.runnable || c.check != c.key.check) {
            return Err(Error::Conflict(
                "a required train check has no local listing".into(),
            ));
        }
        self.report_unlisted(ctx, tip, &unlisted);
        self.report_still_unlisted(ctx, tip, &unlisted, waited);
        evidence.listing_complete = waiting.is_empty();
        let (checks, cached) = self.select_train(ctx, base, evidence, checks, cached);
        let (checks, cached) = relist(
            evidence,
            checks,
            cached,
            self.train.as_mut().expect("claimed train"),
        );
        let settled: HashSet<_> = evidence.passed.iter().chain(&evidence.failed).collect();
        let pending = checks
            .iter()
            .zip(cached)
            .filter(|(c, _)| !settled.contains(&c.key));
        let mut verdicts = HashMap::new();
        let mut plan = self.plan_runs(ctx, tip, pending, &mut verdicts);
        tally.cached = count(settled.len() + verdicts.len());
        self.report_cached(ctx, evidence, &verdicts);
        let (budget, _) = self.admit(ctx, base, tip, &mut plan)?;
        tally.budget = budget;
        let rate = crate::checks::plan::class_rates(ctx).tip();
        let ran = plan.recheck.iter().chain(&plan.queued).map(|c| &c.check);
        if let Some(attempt) = self.train.as_mut() {
            attempt.estimate_run(rate, ran);
        }
        require_running()?;
        self.require_machine_on()?;
        let names: Vec<_> = plan.recheck.iter().map(|c| c.check.clone()).collect();
        let mut runs = if names.is_empty() {
            vec![]
        } else {
            self.work.run(ctx, tip, &names, true, true)
        };
        tally.ran = count(runs.len());
        require_running()?;
        if !plan.queued.is_empty() {
            let (_, queued, _) = self.run_families(ctx, tip, &plan.queued, RunPhase::Train)?;
            runs.extend(queued);
            tally.ran = count(runs.len());
        }
        let admitted: HashMap<_, _> = plan
            .recheck
            .iter()
            .chain(&plan.queued)
            .map(|c| (&c.check, &c.key))
            .collect();
        for run in runs {
            if let Some(&key) = admitted.get(&run.check)
                && (run.outcome == Outcome::Incomplete
                    || run.input_hash.as_ref() == Some(&key.hash))
                && run.failure_key.as_ref().is_none_or(|failed| failed == key)
            {
                verdicts.insert(key.clone(), run);
            }
        }
        self.restore_builds(ctx, tip, &checks, &repairs, &verdicts)?;
        self.note_incomplete(ctx, tip, &checks, &verdicts, true);
        let pending: Vec<&TipCheck> = checks
            .iter()
            .filter(|c| !settled.contains(&c.key))
            .collect();
        drop(settled);
        incomplete::record(
            evidence,
            pending,
            &verdicts,
            &mut waiting,
            tally.budget.as_mut(),
        );
        Ok(waiting)
    }
}
