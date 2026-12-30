//! Search the immutable cut by receipt. A fix or an earlier undo may have
//! changed the head since then, so confirm the failure and its cure there too.

use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};
use std::sync::Arc;

use ignite_core::ids::{CheckName, Commit, TicketId};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::tipround::shared::train::{
    Action, BranchDisposition, Effect, Mutation, Operation, Record, Response,
};
use ignite_core::traits::{Error, Result, RevertOutcome};

use super::watch::unless_ended;
use super::{Claim, Selected, claim, reference, remote, send};
use crate::server::Context;
use crate::tip::dependents::PreflightFailure;
use crate::tip::round::require_running;
use crate::tip::{
    FamilyFilter, ListingPhase, Narrowed, TipCheck, TipLanding, TipOutcome, TipSet, TipVerifier,
    candidate, revert, work,
};

/// Bound speculative combinations. Exhaustion leaves the P0 repair in place.
const MAX_TRIALS: usize = 32;

mod attribute;
mod lanes;
pub(super) use attribute::{TRAIN_SEARCH_SECONDS, search_order};

struct Undo {
    target: Commit,
    sources: Vec<Commit>,
}

/// Why an exclusion could not be built.
struct Blocked {
    error: Error,
    /// A retry at the same head cannot succeed, because the inverse patch conflicts with later
    /// work, or because a check passes at the head and fails after the exclusion.
    conflict: bool,
}

impl From<Error> for Blocked {
    fn from(error: Error) -> Self {
        Self {
            error,
            conflict: false,
        }
    }
}

impl TipVerifier {
    pub(in crate::tip) fn recover_train(
        &mut self,
        ctx: &Context,
        selected: &Selected,
        op: &Operation,
    ) -> Result<TipOutcome> {
        let pin = selected
            .pin
            .as_ref()
            .filter(|p| p.head == selected.commit && ctx.config.effective_train().is_some())
            .ok_or_else(|| Error::Conflict("missing train recovery pin".into()))?;
        self.train = None;
        self.attempt = None;
        self.round_preflight.clear();
        candidate::require_current_policy(ctx)?;
        let (lease, response) = claim(ctx, pin, op.clone())?;
        if matches!(op, Operation::Promote | Operation::Reconcile) {
            return self.deliver(ctx, op, lease, &response);
        }
        if let Operation::Propagate(source) = op {
            return self.propagate(ctx, source, lease, &response);
        }
        if let Some(effect) = &response.effect {
            if effect.intent.operation != *op || effect.finalized_at.is_some() {
                return Err(Error::Conflict("another train effect owns the ref".into()));
            }
            return observe(ctx, lease, effect, false);
        }
        let record = response
            .status
            .active
            .as_ref()
            .filter(|r| r.pin == *pin)
            .ok_or_else(|| Error::Conflict("train recovery was superseded".into()))?;
        let master = ctx.git.tip(&ctx.config.repository.master)?;
        if remote(ctx)?.as_ref() != Some(&pin.head)
            || !ctx.git.is_ancestor(&record.cut, &pin.head)?
        {
            return Err(Error::Conflict(
                "the train ref no longer contains the cut at the selected head".into(),
            ));
        }
        ctx.git.fetch_commit(&pin.head)?;
        let history = self.work.candidate_history(ctx, &master, &record.cut)?;
        work::check_cut(ctx, &response, &master, &history)?;
        let claim = Arc::new(Claim::new(lease, None));
        self.recovery = Some(claim.clone());
        let result = self.recover_under(ctx, op, record, &response, &claim);
        self.recovery = None;
        // A repair that replaced the pin gives the next round a new generation to verify.
        if result.is_err()
            && claim.is_lost()
            && let Ok(Some(head)) = remote(ctx)
            && head != pin.head
        {
            return Ok(TipOutcome::Superseded { by: head });
        }
        result
    }

    /// Every probe and write below first checks `claim`, which the hub can revoke.
    fn recover_under(
        &mut self,
        ctx: &Context,
        op: &Operation,
        record: &Record,
        response: &Response,
        claim: &Claim,
    ) -> Result<TipOutcome> {
        if let Operation::Repair(receipt) = op {
            return self.adopt(ctx, claim, record, response, receipt);
        }
        if let Operation::Recheck(os) = op {
            return self.recheck(ctx, claim, record, *os);
        }
        if let Operation::Exclude(source) = op {
            return claim.renewing(ctx, self.renew_every, || {
                let target = match self.exclude(ctx, record, response, source) {
                    Ok(target) => target,
                    Err(Blocked { error, conflict }) => {
                        claim.with_lease(ctx, |lease| {
                            send(
                                ctx,
                                Action::ExclusionBlocked {
                                    lease,
                                    reason: format!(
                                        "Could not exclude {source} from the train. {error}"
                                    ),
                                    conflict,
                                },
                            )
                        })?;
                        return Err(error);
                    }
                };
                claim.with_lease(ctx, |lease| {
                    let mutation = Mutation {
                        lease,
                        operation: op.clone(),
                        expected_ref: Some(record.pin.head.clone()),
                        target,
                    };
                    self.push_undo(ctx, record, &mutation, Action::Intent(mutation.clone()))
                })
            });
        }
        let groups = self.cut_landings(ctx, record, response)?;
        claim.renewing(ctx, self.renew_every, || match op {
            Operation::Attribute(os) => {
                let failed = response
                    .evidence
                    .iter()
                    .find(|r| r.platform == *os && r.pin == record.pin)
                    .ok_or_else(|| Error::Conflict("missing failure evidence".into()))?;
                // No landing of the cut broke a check that an owed repair fixed.
                let failed: Vec<_> = failed
                    .failed
                    .iter()
                    .filter(|key| !record.owes_check(key))
                    .cloned()
                    .collect();
                self.attribute(ctx, claim, response, record, &groups, &failed)
            }
            Operation::RevertStaging(source) => {
                self.stage_undo(ctx, claim, response, record, &groups, source)
            }
            _ => Err(Error::Conflict("no train revert to recover".into())),
        })
    }

    /// The prior train's receipts can already be ancestors of master.
    /// Read the exact saved commits instead of searching this cut for them.
    fn exclude(
        &mut self,
        ctx: &Context,
        record: &Record,
        response: &Response,
        source: &Commit,
    ) -> std::result::Result<Commit, Blocked> {
        let base = &record.pin.head;
        if response.exclusions.first().map(|g| &g.receipt) != Some(source) {
            return Err(Error::Conflict("missing original exclusion group".into()).into());
        }
        let mut undone = Vec::new();
        let mut commits = Vec::new();
        for group in &response.exclusions {
            if group.commits.last() != Some(&group.receipt) || group.tickets.is_empty() {
                return Err(Error::Conflict("incomplete deferred landing".into()).into());
            }
            let mut paths = Vec::new();
            for commit in &group.commits {
                if !ctx.git.is_ancestor(commit, base)? || commits.contains(commit) {
                    return Err(Error::Conflict(format!("invalid deferred commit {commit}")).into());
                }
                paths.extend(ctx.git.commit_paths(commit)?);
                commits.push(commit.clone());
            }
            undone.push(TipLanding {
                ticket: Some(group.tickets[0].0.clone()),
                commits: group.commits.clone(),
                paths,
                gated_base: None,
            });
        }
        Self::safe_history(ctx, &undone).map_err(Error::Conflict)?;
        let message = format!(
            "{}deferred work from the release train\n\nThe original commits are {}.",
            revert::REVERT_PREFIX,
            commits
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        );
        let RevertOutcome::Clean { commit } =
            ctx.git.revert(&ctx.repo, base, &commits, &message)?
        else {
            return Err(Blocked {
                error: Error::Conflict("the exclusion conflicts with later work".into()),
                conflict: true,
            });
        };
        if commit == *base {
            return Err(Error::Conflict("no exclusion commit was produced".into()).into());
        }
        let listing = self.undo_checks(ctx, &commit, &[])?;
        self.record_preflight(ctx, &listing);
        let paths: Vec<_> = undone.into_iter().flat_map(|l| l.paths).collect();
        self.exclusion_preflight(ctx, base, &commit, &paths)
            .map_err(|failure| match failure {
                PreflightFailure::Fails(checks) => Blocked {
                    error: Error::Conflict(format!(
                        "these checks pass at {base} and fail after the exclusion: {}",
                        checks
                            .iter()
                            .map(ToString::to_string)
                            .collect::<Vec<_>>()
                            .join(", ")
                    )),
                    conflict: true,
                },
                failure => {
                    Error::Conflict(format!("incomplete exclusion preflight: {failure:?}")).into()
                }
            })?;
        Ok(commit)
    }

    /// Git groups a run of commits by ticket. A single receipt can include
    /// several tickets, and bisection must never split that bundle.
    pub(super) fn cut_landings(
        &self,
        ctx: &Context,
        record: &Record,
        response: &Response,
    ) -> Result<Vec<TipLanding>> {
        let history = self
            .work
            .landings(ctx, &record.expected_master, &record.cut)?;
        let mut out = Vec::new();
        for group in &response.groups {
            let members: Vec<_> = history
                .iter()
                .filter(|l| l.commits.iter().any(|c| group.commits.contains(c)))
                .collect();
            if members.iter().flat_map(|l| &l.commits).ne(&group.commits) {
                return Err(Error::Conflict(
                    "a landing crosses a receipt boundary".into(),
                ));
            }
            out.push(TipLanding {
                ticket: group.tickets.first().map(|(ticket, _)| ticket.clone()),
                commits: group.commits.clone(),
                paths: members.iter().flat_map(|l| l.paths.clone()).collect(),
                gated_base: None,
            });
        }
        Ok(out)
    }

    /// Try the culprit alone first. Only a conflict or a substantive failure
    /// justifies adding a dependent. Search by count so an incidental word
    /// match never costs another landing when a smaller undo already passes.
    fn smallest_undo(
        &self,
        ctx: &Context,
        record: &Record,
        response: &Response,
        groups: &[TipLanding],
        check: &TipCheck,
        source: &Commit,
    ) -> Result<Option<Undo>> {
        let Some(start) = groups.iter().position(|l| l.last() == Some(source)) else {
            return Ok(None);
        };
        let mut queue = VecDeque::from([vec![start]]);
        let mut seen = HashSet::new();
        let mut edges = std::collections::HashMap::new();
        while let Some(indices) = queue.pop_front() {
            require_running()?;
            self.require_machine_on()?;
            if !seen.insert(indices.clone()) {
                continue;
            }
            if seen.len() > MAX_TRIALS {
                break;
            }
            let undone: Vec<_> = indices.iter().map(|&i| groups[i].clone()).collect();
            if Self::safe_history(ctx, &undone).is_err() {
                continue;
            }
            if let Some(target) = self.test_undo(ctx, &record.pin.head, &[check], &undone)? {
                return Ok(Some(Undo {
                    target,
                    sources: indices
                        .iter()
                        .map(|&i| response.groups[i].receipt.clone())
                        .collect(),
                }));
            }
            for &i in &indices {
                let linked = match edges.entry(i) {
                    std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
                    std::collections::hash_map::Entry::Vacant(entry) => {
                        let inferred = self
                            .dependents(ctx, &groups[i], &record.cut)
                            .map_err(Error::Conflict)?;
                        let linked = (i + 1..groups.len())
                            .filter(|&j| {
                                let g = &response.groups[j];
                                groups[j].ticket.is_some()
                                    && !response.dispositions.iter().any(|d| d.source == g.receipt)
                                    && (response.groups[i].dependents.contains(&g.receipt)
                                        || inferred.iter().any(|l| {
                                            l.commits.iter().any(|c| g.commits.contains(c))
                                        }))
                            })
                            .collect::<Vec<_>>();
                        entry.insert(linked)
                    }
                };
                for &j in linked.iter() {
                    if !indices.contains(&j) {
                        let mut next = indices.clone();
                        next.push(j);
                        next.sort_unstable();
                        queue.push_back(next);
                    }
                }
            }
        }
        Ok(None)
    }

    /// The commit that undoes `undone` on `base`, when every check of `checks` passes there.
    /// The commit message names the first one.
    fn test_undo(
        &self,
        ctx: &Context,
        base: &Commit,
        checks: &[&TipCheck],
        undone: &[TipLanding],
    ) -> Result<Option<Commit>> {
        let commits: Vec<_> = undone.iter().flat_map(|l| l.commits.clone()).collect();
        let [check, others @ ..] = checks else {
            return Ok(None);
        };
        // The message calls the landings after the first `count` dependents of the culprits.
        let count = if others.is_empty() { 1 } else { undone.len() };
        let mut message =
            revert::message(ctx, base, check, undone, count).map_err(Error::Conflict)?;
        if !others.is_empty() {
            message.push_str("\nThese checks also failed there and pass with them undone:\n");
            for other in others {
                message.push_str(other.check.as_str());
                message.push('\n');
            }
        }
        // Git takes integration order and applies the inverse patches newest first.
        let RevertOutcome::Clean { commit } =
            ctx.git.revert(&ctx.repo, base, &commits, &message)?
        else {
            return Ok(None);
        };
        if commit == *base {
            return Ok(None);
        }
        let names: Vec<_> = checks.iter().map(|c| c.check.clone()).collect();
        let runs = self.try_probe(ctx, &commit, &names, true)?;
        let outcome = |name: &CheckName| runs.iter().find(|r| r.check == *name).map(|r| r.outcome);
        if names
            .iter()
            .any(|name| outcome(name) == Some(Outcome::Fail))
        {
            return Ok(None);
        }
        if names
            .iter()
            .any(|name| outcome(name) != Some(Outcome::Pass))
        {
            return Err(Error::Conflict("the revert probe has no verdict".into()));
        }
        let paths: Vec<_> = undone.iter().flat_map(|l| l.paths.clone()).collect();
        match self.revert_preflight(ctx, &commit, &paths, &check.check) {
            Ok(()) => Ok(Some(commit)),
            Err(PreflightFailure::Fails(_)) => Ok(None),
            Err(error) => Err(Error::Conflict(format!(
                "incomplete revert preflight: {error:?}"
            ))),
        }
    }

    fn publish_undo(
        &self,
        ctx: &Context,
        record: &Record,
        undo: Undo,
        result: &ResultKey,
        owner: TicketId,
    ) -> Result<TipOutcome> {
        let pin = &record.pin;
        let operation = Operation::RevertTrain(undo.sources[0].clone());
        let (lease, response) = claim(ctx, pin, operation.clone())?;
        if response.effect.is_some() {
            return Err(Error::Conflict("observe the previous push first".into()));
        }
        let mutation = Mutation {
            lease,
            operation,
            expected_ref: Some(pin.head.clone()),
            target: undo.target,
        };
        let action = Action::Defer {
            mutation: mutation.clone(),
            sources: undo.sources,
            result: result.clone(),
            owner,
        };
        self.push_undo(ctx, record, &mutation, action)
    }

    /// Lists only the families that an undo, an attribution or the settling of a conflicting
    /// repair needs at `tip`: build families, the families of `needed`, and the families of any
    /// configured revert preflight checks.
    /// Costly families whose needed checks all belong to groups are narrowed to those checks.
    pub(super) fn undo_checks(
        &self,
        ctx: &Context,
        tip: &Commit,
        needed: &[CheckName],
    ) -> Result<TipSet> {
        let mut witnesses: BTreeSet<CheckName> = needed.iter().cloned().collect();
        witnesses.extend(ctx.config.revert.preflight_checks.iter().cloned());
        let families: BTreeSet<String> = witnesses
            .iter()
            .map(|check| check.family().to_owned())
            .collect();
        let edited: BTreeMap<String, Vec<String>> = families
            .iter()
            .filter(|family| {
                witnesses
                    .iter()
                    .filter(|check| check.family() == family.as_str())
                    .all(|check| check.as_str().contains('/'))
            })
            .map(|family| (family.clone(), Vec::new()))
            .collect();
        let off = self
            .fleet_notice()
            .map_or_else(BTreeSet::new, |notice| notice.off_platforms);
        let narrowed = Narrowed {
            edited: &edited,
            required: true,
        };
        self.work.candidate_checks(
            ctx,
            tip,
            ListingPhase::All,
            &witnesses,
            &off,
            FamilyFilter::Required(&families, Some(narrowed)),
            true,
        )
    }

    /// Undoes on `staging` a landing that the train already undid, if it fails there as well and
    /// the undo passes the gate. Otherwise `staging` retains the landing, and its owner repairs it
    /// in place.
    ///
    /// Verification still comes first, and the undo ends once the train needs this machine
    /// ([`Self::staging_undo_unless`]). Promotion does wait for this decision, so the listing at
    /// `staging` covers only build families and the families of the failing evidence and preflight
    /// checks rather than every family in the manifest.
    fn stage_undo(
        &mut self,
        ctx: &Context,
        claim: &Claim,
        response: &Response,
        record: &Record,
        groups: &[TipLanding],
        source: &Commit,
    ) -> Result<TipOutcome> {
        let decision = response
            .dispositions
            .iter()
            .find(|d| {
                &d.source == source
                    && d.staging == BranchDisposition::Pending
                    && matches!(d.train, BranchDisposition::Removed(_))
            })
            .ok_or_else(|| Error::Conflict("the staging revert is no longer pending".into()))?;
        let undone: Vec<_> = groups
            .iter()
            .filter(|l| {
                response
                    .dispositions
                    .iter()
                    .any(|d| d.train == decision.train && l.last() == Some(&d.source))
            })
            .cloned()
            .collect();
        let retain = || {
            // A cancelled check or gate proves nothing about the undo.
            require_running()?;
            claim.with_lease(ctx, |lease| {
                send(
                    ctx,
                    Action::Retain {
                        lease,
                        rejected_at: None,
                    },
                )
            })?;
            Ok(TipOutcome::Recovered)
        };
        let staging = &ctx.config.repository.staging;
        let base = ctx.git.tip(staging)?;
        if undone.is_empty()
            || !ctx.git.is_ancestor(&record.cut, &base)?
            || Self::safe_history(ctx, &undone).is_err()
        {
            return retain();
        }
        let evidence: Vec<CheckName> = decision.evidence.iter().map(|k| k.check.clone()).collect();
        let listing = match self
            .staging_undo_unless(ctx, claim, || self.undo_checks(ctx, &base, &evidence))
        {
            Ok(listing) => listing?,
            Err(by) => return Ok(TipOutcome::Superseded { by }),
        };
        self.record_preflight(ctx, &listing);
        let this = &*self;
        let undo = || {
            let Some(check) = listing.checks.iter().find(|c| {
                c.runnable
                    && decision
                        .evidence
                        .iter()
                        .any(|k| k.check == c.check && k.platform == c.key.platform)
            }) else {
                return retain();
            };
            let failed = this.try_probe(ctx, &base, std::slice::from_ref(&check.check), true)?;
            if !failed.iter().any(|r| {
                r.check == check.check
                    && r.outcome == Outcome::Fail
                    && r.input_hash.as_ref() == Some(&check.key.hash)
            }) {
                return retain();
            }
            let Ok(Some(target)) = this.test_undo(ctx, &base, &[check], &undone) else {
                return retain();
            };
            if !matches!(this.work.staging_gate(ctx, &target, &|| ()), Ok(Some(_))) {
                return retain();
            }
            let holder = format!("{}:train-revert:{}", ctx.machine, record.pin.train.0);
            let held = this
                .take_lease(ctx, &holder, &undone[0], &base)
                .map_err(Error::Conflict)?;
            if ctx.git.tip(staging)? != base || !held.confirmed() {
                return retain();
            }
            claim.with_lease(ctx, |lease| {
                let mutation = Mutation {
                    lease,
                    operation: Operation::RevertStaging(source.clone()),
                    expected_ref: Some(base.clone()),
                    target,
                };
                this.push_undo(ctx, record, &mutation, Action::Intent(mutation.clone()))
            })
        };
        match this.staging_undo_unless(ctx, claim, undo) {
            Ok(outcome) => outcome,
            Err(by) => Ok(TipOutcome::Superseded { by }),
        }
    }

    /// Runs `work`, a part of an undo on `staging`, and ends its commands once the train needs
    /// this machine: to verify its head, or to search for the culprits of a new failure. The
    /// error is the train's head then.
    fn staging_undo_unless<T>(
        &self,
        ctx: &Context,
        claim: &Claim,
        work: impl FnOnce() -> T,
    ) -> std::result::Result<T, Commit> {
        unless_ended(
            "the revert of a landing on staging",
            |asked| {
                self.train_takes(ctx, claim, asked, |op| {
                    matches!(op, Operation::Attribute(_))
                })
            },
            work,
        )
    }

    fn push_undo(
        &self,
        ctx: &Context,
        record: &Record,
        mutation: &Mutation,
        action: Action,
    ) -> Result<TipOutcome> {
        let branch = destination(ctx, &mutation.operation)?;
        let expected = mutation
            .expected_ref
            .as_ref()
            .expect("reverts advance an existing ref");
        require_running()?;
        self.require_machine_on()?;
        candidate::require_current_policy(ctx)?;
        if ctx.git.tip(&ctx.config.repository.master)? != record.expected_master
            || remote(ctx)?.as_ref() != Some(&record.pin.head)
            || ctx.git.tip(branch)? != *expected
        {
            return Err(Error::Conflict("the revert base changed".into()));
        }
        if !crate::steps::refuse_stop(&format!("the revert push to {branch} has begun")) {
            return Err(Error::Conflict(
                "the round was stopped before the revert".into(),
            ));
        }
        let result = (|| {
            let (_, grant) = send(ctx, action)?;
            let effect = grant
                .effect
                .filter(|e| e.intent == *mutation)
                .ok_or_else(|| Error::Conflict("the hub did not record this revert".into()))?;
            let rejected = grant.push_authorized
                && matches!(
                    ctx.git
                        .push_expected(&ctx.repo, &mutation.target, branch, expected),
                    Ok(ignite_core::traits::Push::Rejected { .. })
                );
            observe(ctx, mutation.lease.clone(), &effect, rejected)
        })();
        crate::steps::allow_stop();
        result
    }
}

fn destination<'a>(ctx: &'a Context, op: &Operation) -> Result<&'a str> {
    match op {
        Operation::RevertTrain(_) | Operation::Exclude(_) => reference(ctx),
        Operation::RevertStaging(_) => Ok(&ctx.config.repository.staging),
        _ => Err(Error::Invalid("not a train revert".into())),
    }
}

fn observe(
    ctx: &Context,
    lease: ignite_core::tipround::shared::train::Lease,
    effect: &Effect,
    rejected: bool,
) -> Result<TipOutcome> {
    let intent = &effect.intent;
    let mut head = ctx.git.tip(destination(ctx, &intent.operation)?)?;
    // A normal landing may have advanced staging before crash recovery.
    if matches!(intent.operation, Operation::RevertStaging(_))
        && head != intent.target
        && (rejected || Some(&head) != intent.expected_ref.as_ref())
    {
        if !rejected && ctx.git.is_ancestor(&intent.target, &head)? {
            head = intent.target.clone();
        } else {
            send(
                ctx,
                Action::Retain {
                    lease,
                    rejected_at: Some(head),
                },
            )?;
            return Ok(TipOutcome::Recovered);
        }
    }
    let (_, reply) = send(
        ctx,
        Action::Observed {
            lease,
            effect: intent.id(),
            remote: Some(head),
        },
    )?;
    if reply.effect.is_some_and(|e| e.finalized_at.is_some()) {
        Ok(TipOutcome::Recovered)
    } else {
        Err(Error::Conflict(
            "the remote does not contain the recorded revert".into(),
        ))
    }
}
