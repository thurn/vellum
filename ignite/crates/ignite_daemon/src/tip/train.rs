//! Only the hub can choose a cut. Staging supplies its integration history,
//! while the private ref supplies the tree that every verifier must build.

use std::sync::{Mutex, PoisonError};

use ignite_core::config::Os;
use ignite_core::ids::Commit;
use ignite_core::protocol::hub::{TipClaim, TipClaimReply};
use ignite_core::tipround::shared::train::{
    Action, Lease, Mutation, Operation, Phase, Pin, Request, Response, VERSION,
};
use ignite_core::tipround::shared::{Command, Reply};
use ignite_core::traits::{Error, Push, Result};

use super::{TipVerifier, candidate::Selected};
use crate::server::Context;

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
pub(super) fn send(ctx: &Context, action: Action) -> Result<(Reply, Response)> {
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
            return Ok(None);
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
            return Ok(None);
        };
        if record.phase != Phase::Verifying {
            return Ok(None);
        }
        super::work::check_cut(ctx, &response, &master, &history)?;
        let pin = &record.pin;
        if observed.as_ref() != Some(&pin.head) {
            return Err(Error::Conflict(format!(
                "the train ref is not at {}",
                pin.head
            )));
        }
        Ok(reply
            .selected
            .filter(|head| head == &pin.head)
            .map(|commit| Selected {
                commit,
                descendant: None,
                pin: Some(pin.clone()),
            }))
    }

    pub(super) fn claim_train(
        &self,
        ctx: &Context,
        selected: &Selected,
    ) -> Result<Option<Attempt>> {
        match (&selected.pin, ctx.config.effective_train()) {
            (None, None) => Ok(None),
            (Some(pin), Some(_)) if pin.head == selected.commit => {
                let platform = self.canonical_platform(ctx).ok_or_else(|| {
                    Error::Conflict("this host is not a canonical train verifier".into())
                })?;
                if remote(ctx)?.as_ref() != Some(&pin.head) {
                    return Err(Error::Conflict(
                        "the train ref moved before verification".into(),
                    ));
                }
                ctx.git.fetch_commit(&pin.head)?;
                let (lease, response) = claim(ctx, pin, Operation::Verify(platform))?;
                let record = response
                    .status
                    .active
                    .as_ref()
                    .filter(|r| r.pin == *pin && r.phase == Phase::Verifying)
                    .ok_or_else(|| Error::Conflict("the train generation changed".into()))?;
                let base = &record.expected_master;
                let history = self.work.candidate_history(ctx, base, &record.cut)?;
                super::work::check_cut(ctx, &response, base, &history)?;
                if !ctx.git.is_ancestor(&record.cut, &pin.head)? {
                    return Err(Error::Conflict("the train head lost its cut".into()));
                }
                Ok(Some(Attempt {
                    base: base.clone(),
                    platform,
                    policy_hash: response.policy_hash.ok_or_else(|| {
                        Error::Conflict("the train has no confirmed verification policy".into())
                    })?,
                    lease: Mutex::new(lease),
                }))
            }
            _ => Err(Error::Conflict(
                "the train policy changed before verification".into(),
            )),
        }
    }

    pub(super) fn verifier_command(&self, ctx: &Context, request: Command) -> Result<Reply> {
        match &self.train {
            None => ctx.hub.candidate_round(&request),
            Some(attempt) => attempt.with_lease(ctx, |lease| {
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
            Some(attempt) => attempt.with_lease(ctx, |lease| {
                send(ctx, Action::Batch { lease, claim })?
                    .1
                    .batch
                    .ok_or_else(|| Error::Conflict("missing train batch decision".into()))
            }),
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
    platform: Os,
    policy_hash: ignite_core::ids::InputHash,
    lease: Mutex<Lease>,
}

impl Attempt {
    pub(super) fn check_base(&self, master: &Commit) -> Result<()> {
        if master != &self.base {
            return Err(Error::Conflict("master moved outside the train".into()));
        }
        Ok(())
    }

    /// A renewal revokes the previous serial. Keep a batch request and
    /// concurrent renewals in order, including those from the claim timer.
    pub(super) fn with_lease<T>(
        &self,
        ctx: &Context,
        f: impl FnOnce(Lease) -> Result<T>,
    ) -> Result<T> {
        let mut lease = self.lease.lock().unwrap_or_else(PoisonError::into_inner);
        if lease.expires_at.seconds_since(ctx.clock.now())
            < ignite_store::hub::tips::CLAIM_SECONDS / 2.0
        {
            let (_, reply) = send(ctx, Action::Renew(lease.clone()))?;
            *lease = reply
                .lease
                .filter(|new| new.pin == lease.pin && new.writer == ctx.machine)
                .ok_or_else(|| Error::Conflict("the train lease was not renewed".into()))?;
        }
        f(lease.clone())
    }
}

impl TipVerifier {
    /// Run only against the leased head. The hub decides when all platforms
    /// have finished. A platform never promotes, reverts or selects a prefix.
    pub(super) fn verify_train(
        &mut self,
        ctx: &Context,
        last: &Commit,
        tip: &Commit,
        scope: &super::coverage::Scope<'_>,
        tally: &mut super::meter::Tally,
    ) -> Result<super::TipOutcome> {
        use super::{ListingPhase, TipOutcome, families::RunPhase};
        use ignite_core::protocol::Outcome;
        use ignite_core::tipround::shared::train::Evidence;
        self.listed.clear();
        self.own_outputs.clear();
        let listing = self.candidate_checks(ctx, tip, ListingPhase::All)?;
        self.record_listing(&listing);
        let required = scope.required(
            ctx,
            listing.checks,
            listing.unlisted,
            &listing.defer_platforms,
        )?;
        let checks = required.checks;
        let mut verdicts = std::collections::HashMap::new();
        let mut plan = self.plan_runs(ctx, tip, checks.iter().zip(required.cached), &mut verdicts);
        tally.cached = super::verify::count(verdicts.len());
        (tally.budget, _) = self.admit(ctx, last, tip, &mut plan)?;
        super::round::require_running()?;
        self.run_rechecks(ctx, tip, &checks, &plan.recheck, &mut verdicts, tally);
        let (_, runs, _) = self.run_families(ctx, tip, &plan.queued, RunPhase::BeforeMaster)?;
        self.record_runs(&checks, runs, &mut verdicts, tally);
        super::round::require_running()?;
        self.require_machine_on()?;
        let train = self.train.as_ref().expect("claimed train");
        let platform = train.platform;
        let mut waiting: Vec<_> = required.unlisted.iter().map(|u| u.name.clone()).collect();
        let mut owners = std::collections::HashMap::new();
        let hosts = ctx.config.candidate_hosts();
        let complete = train.with_lease(ctx, |lease| {
            let mut evidence = Evidence {
                pin: lease.pin.clone(),
                platform,
                policy_hash: train.policy_hash.clone(),
                listing_complete: waiting.is_empty() && required.deferred.is_empty(),
                required: Vec::new(),
                passed: Vec::new(),
                failed: Vec::new(),
            };
            for check in &checks {
                let owner = check.key.platform.or_else(|| {
                    *owners
                        .entry(&check.family)
                        .or_insert_with(|| ctx.config.portable_verifier(&check.family))
                });
                if owner.is_none_or(|os| !hosts.contains_key(&os)) {
                    evidence.listing_complete = false;
                    waiting.push(check.check.clone());
                }
                if owner != Some(platform) {
                    continue;
                }
                evidence.required.push(check.key.clone());
                match verdicts.get(&check.key).map(|run| run.outcome) {
                    Some(Outcome::Pass) => evidence.passed.push(check.key.clone()),
                    Some(Outcome::Fail) => evidence.failed.push(check.key.clone()),
                    _ => waiting.push(check.check.clone()),
                }
            }
            let complete = evidence.listing_complete && waiting.is_empty();
            send(ctx, Action::Evidence { lease, evidence })?;
            Ok(complete)
        })?;
        if !complete {
            self.request(
                ctx,
                Command::Finished {
                    commit: tip.clone(),
                    platform,
                    broken_build: false,
                },
            )?;
        }
        Ok(TipOutcome::Waiting {
            checks: waiting,
            unrunnable: Vec::new(),
        })
    }
}
