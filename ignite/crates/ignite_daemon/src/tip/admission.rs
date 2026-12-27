//! Candidate checks share one fleet allowance. All misses, including build checks,
//! retries of cached failures and checks with a regression, need a reservation.
//! Estimates use the same median check cost and one startup per family as the gate.

use super::{TipCheck, TipRun, TipVerifier, Unlisted, run_plan::RunPlan, verdict, verify::count};
use crate::server::Context;
use ignite_core::gate::GateCheck;
use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::{Outcome, hub::ResultKey};
use ignite_core::tipround::{
    RoundBudget, candidate_budget,
    shared::{Command, NO_RESULT},
};
use ignite_core::traits::{Error, Result};
use std::collections::{BTreeSet, HashMap, HashSet};

impl TipVerifier {
    pub(super) fn begin_attempt(&mut self, ctx: &Context, tip: &Commit) -> Result<()> {
        self.waivers = super::waiver::Waivers::default();
        self.attempt = None;
        self.displaced_catches.clear();
        if let Some(platform) = self.canonical_platform(ctx) {
            let reply = self.verifier_command(
                ctx,
                Command::Begin {
                    commit: tip.clone(),
                    platform,
                },
            )?;
            self.waivers.grants = reply.waivers;
            match reply.displaced_catches {
                Some(checks) => self.displaced_catches = checks,
                None if ctx.config.gate.zero_extra_builds => {
                    return Err(Error::Conflict(
                        "the hub could not confirm displaced gate checks".to_owned(),
                    ));
                }
                None => {}
            }
            self.attempt = Some(
                reply
                    .serial
                    .ok_or_else(|| Error::Conflict("the hub did not grant this attempt".into()))?,
            );
        }
        self.check_pin(ctx, tip)
    }

    pub(super) fn request(
        &self,
        ctx: &Context,
        request: Command,
    ) -> Result<ignite_core::tipround::shared::Reply> {
        let serial = self
            .attempt
            .ok_or_else(|| Error::Conflict("no active verifier attempt".into()))?;
        self.verifier_command(
            ctx,
            Command::Attempt {
                serial,
                request: Box::new(request),
            },
        )
    }

    pub(super) fn check_pin(&self, ctx: &Context, tip: &Commit) -> Result<()> {
        if ctx.config.effective_candidate().is_none() {
            return Ok(());
        }
        let platform = self.canonical_platform(ctx).ok_or_else(|| {
            Error::Conflict(format!("this machine is not assigned candidate {tip}"))
        })?;
        // Revalidate the assignment with the hub before a listing can build a
        // product. A delayed verb may have outlived its pin or a policy change.
        let reply = self.request(
            ctx,
            Command::Reserve {
                commit: tip.clone(),
                platform,
                checks: Vec::new(),
            },
        )?;
        if ctx.config.revert_first() && reply.revert_first != Some(true) {
            return Err(Error::Conflict(
                "the hub has not confirmed automatic recovery".into(),
            ));
        }
        Ok(())
    }

    pub(super) fn share_uncached_passes(
        &self,
        ctx: &Context,
        tip: &Commit,
        checks: &[TipCheck],
        verdicts: &mut HashMap<ResultKey, TipRun>,
    ) -> Result<()> {
        let Some(platform) = self.canonical_platform(ctx) else {
            return Ok(());
        };
        if checks.iter().all(|check| check.reuse) {
            return Ok(());
        }
        let passed = checks
            .iter()
            .filter(|check| check.runnable && !check.reuse)
            .filter(|check| {
                verdicts
                    .get(&check.key)
                    .is_some_and(|run| run.outcome == Outcome::Pass)
            })
            .map(|check| check.key.clone())
            .collect();
        let reply = self.request(
            ctx,
            Command::Evidence {
                commit: tip.clone(),
                platform,
                passed,
            },
        )?;
        let peers: HashSet<_> = reply.passed.into_iter().collect();
        for check in checks
            .iter()
            .filter(|check| !check.runnable && !check.reuse && peers.contains(&check.key))
        {
            verdicts
                .entry(check.key.clone())
                .or_insert_with(|| verdict(check, Outcome::Pass, None));
        }
        Ok(())
    }

    /// Reports the checks that kept this platform from promoting the pin. `waiting` holds
    /// every required check without a verdict, which after a large change can be every check
    /// in the repository. The report keeps every failure, every incomplete run and every check
    /// with an open regression, but names at most `MAX_OBSTACLES` of the checks that simply
    /// have no result, and counts the rest.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn finish_candidate(
        &self,
        ctx: &Context,
        tip: &Commit,
        broken_build: bool,
        failed: &[&TipCheck],
        waiting: &[CheckName],
        verdicts: &HashMap<ResultKey, TipRun>,
        left: &Left<'_>,
    ) -> Result<()> {
        use ignite_core::protocol::hub::IncompleteReason;
        use ignite_core::tipround::shared::{MAX_OBSTACLES, Obstacle};
        let Some(platform) = self.canonical_platform(ctx) else {
            return Ok(());
        };
        if !ctx.config.revert_first() {
            self.request(
                ctx,
                Command::Finished {
                    commit: tip.clone(),
                    platform,
                    broken_build,
                },
            )?;
            return Ok(());
        }
        let mut obstacles = Vec::new();
        for check in failed.iter().filter(|c| c.runnable) {
            let cause = if check.is_build() {
                ignite_core::tipround::shared::BUILD_FAILURE
            } else {
                ignite_core::tipround::shared::FAILED_CHECK
            };
            obstacles.push(Obstacle {
                check: check.check.clone(),
                cause: cause.to_owned(),
                inputs: check.inputs.to_vec(),
                // The tip does not compile, and no revert this round took the cause away.
                broken_build: broken_build && check.is_build() && self.reverted.is_empty(),
                infrastructure: false,
                repair: None,
            });
        }
        // The same name is waiting once for each platform that has to pass it.
        let waiting: BTreeSet<&CheckName> = waiting.iter().collect();
        let mut runs: HashMap<&CheckName, &TipRun> = HashMap::new();
        for run in verdicts.values() {
            // A run that says why it is incomplete explains the check better than one without.
            let kept = runs.entry(&run.check).or_insert(run);
            if kept.build.is_none() && kept.reason.is_none() {
                *kept = run;
            }
        }
        let mut unrun = Vec::new();
        for check in waiting {
            let run = runs.get(check).copied();
            let build = run.and_then(|r| r.build.as_ref());
            let reason = run.and_then(|r| r.reason.as_ref());
            let (cause, specific) = match (build, reason) {
                (Some(product), _) => (
                    format!("machine build failure for {product} on {}", self.host),
                    true,
                ),
                (_, Some(reason)) => (format!("incomplete on {} ({reason:?})", self.host), true),
                _ => (left.unrun_cause(check, &self.host), false),
            };
            let obstacle = Obstacle {
                check: check.clone(),
                cause,
                inputs: Vec::new(),
                broken_build: false,
                infrastructure: build.is_some()
                    || matches!(
                        reason,
                        Some(
                            IncompleteReason::BuildFailed
                                | IncompleteReason::CannotRun
                                | IncompleteReason::Hung
                        )
                    ),
                repair: None,
            };
            // A check with an open regression names the ticket that owns its repair.
            if specific || left.regressions.contains(check) {
                obstacles.push(obstacle);
            } else {
                unrun.push(obstacle);
            }
        }
        let omitted = u32::try_from(unrun.len().saturating_sub(MAX_OBSTACLES)).unwrap_or(u32::MAX);
        unrun.truncate(MAX_OBSTACLES);
        obstacles.append(&mut unrun);
        self.request(
            ctx,
            Command::Blocked {
                commit: tip.clone(),
                platform,
                broken_build,
                obstacles,
                omitted,
            },
        )?;
        Ok(())
    }

    fn nightly(
        &self,
        ctx: &Context,
        tip: &Commit,
        checks: Vec<ResultKey>,
    ) -> Result<HashSet<ResultKey>> {
        let platform = self
            .canonical_platform(ctx)
            .ok_or_else(|| Error::Conflict("no canonical platform".into()))?;
        let reply = self.request(
            ctx,
            Command::Nightly {
                commit: tip.clone(),
                platform,
                checks,
            },
        )?;
        Ok(reply
            .nightly
            .ok_or_else(|| Error::Conflict("no confirmed nightly selection".into()))?
            .into_iter()
            .collect())
    }

    pub(super) fn peer_selection(
        &self,
        ctx: &Context,
        tip: &Commit,
        scope: &super::coverage::Scope<'_>,
        checks: &[TipCheck],
    ) -> Result<HashSet<ResultKey>> {
        if !ctx.config.family_shares() {
            return scope.peer_after(ctx, tip, checks);
        }
        let mut keys = self.nightly(ctx, tip, Vec::new())?;
        let eligible: HashSet<_> = checks
            .iter()
            .filter(|c| {
                !c.runnable
                    && c.reuse
                    && !c.is_build()
                    && !c.witness()
                    && !self.displaced_catches.contains(&c.check)
                    && !ctx.config.rules.is_protected(c.check.as_str())
            })
            .map(|c| &c.key)
            .collect();
        keys.retain(|k| eligible.contains(k));
        Ok(keys)
    }

    /// A denied reservation never counts as a passing check. Report the unmet
    /// obligation and let a fresh cut try again with any new exact cache hits.
    #[allow(clippy::too_many_lines)]
    pub(super) fn admit(
        &self,
        ctx: &Context,
        last: &Commit,
        tip: &Commit,
        plan: &mut RunPlan<'_>,
    ) -> Result<(Option<RoundBudget>, Option<String>)> {
        let Some(budget) = candidate_budget(&ctx.config, 0.0) else {
            return Ok((None, None));
        };
        let platform = self
            .canonical_platform(ctx)
            .ok_or_else(|| Error::Conflict("no canonical platform".into()))?;
        // A scarce reservation must cover displaced witnesses before ordinary work.
        plan.recheck.extend(plan.queued.extract_if(.., |c| {
            c.witness() || self.displaced_catches.contains(&c.check)
        }));
        plan.recheck
            .sort_by_key(|c| !self.displaced_catches.contains(&c.check));
        let mut asked: Vec<_> = plan.recheck.iter().chain(&plan.queued).copied().collect();
        let mut report = RoundBudget {
            seconds: budget.seconds,
            rate: budget.rate,
            forced: count(plan.recheck.len()),
            within: count(plan.queued.len()),
            after: count(plan.nightly.len()),
            ..RoundBudget::default()
        };
        if asked.is_empty() {
            return Ok((Some(report), None));
        }
        let scores = self.score(ctx, last, tip, &asked).ok_or_else(|| {
            Error::Conflict(format!(
                "cannot estimate the candidate check costs at {tip}"
            ))
        })?;
        let value = |c: &&TipCheck| scores.value(c);
        // Under a tight budget, cover displaced gate catches first, then failure retries and
        // cache-disabled checks, then stage-history witnesses ranked by value.
        plan.recheck.sort_by(|a, b| {
            let tier = |c: &TipCheck| {
                if self.displaced_catches.contains(&c.check) {
                    0u8
                } else if !c.witness() {
                    1u8
                } else {
                    2u8
                }
            };
            tier(a)
                .cmp(&tier(b))
                .then_with(|| value(b).total_cmp(&value(a)))
                .then_with(|| a.check.cmp(&b.check))
        });
        if self.train.is_none() && ctx.config.family_shares() && !plan.queued.is_empty() {
            let required: HashSet<_> = plan
                .recheck
                .iter()
                .chain(&plan.queued)
                .filter(|c| {
                    c.is_build()
                        || !c.reuse
                        || ctx.config.rules.is_protected(c.check.as_str())
                        || self.carried.contains(&c.check)
                })
                .chain(&plan.recheck)
                .map(|c| &c.check)
                .collect();
            let overflow =
                ignite_core::tipround::nightly_overflow(&scores.scoring.checks, &required);
            let proposed: Vec<_> = plan
                .queued
                .iter()
                .filter(|c| overflow.contains(&c.check))
                .map(|c| c.key.clone())
                .collect();
            if !proposed.is_empty() {
                let accepted = self.nightly(ctx, tip, proposed)?;
                plan.nightly.extend(plan.queued.extract_if(.., |c| {
                    overflow.contains(&c.check) && accepted.contains(&c.key)
                }));
            }
            plan.queued.sort_by(|a, b| {
                let protected = |c: &TipCheck| {
                    c.is_build()
                        || ctx.config.rules.is_protected(c.check.as_str())
                        || self.carried.contains(&c.check)
                };
                protected(b)
                    .cmp(&protected(a))
                    .then_with(|| value(b).total_cmp(&value(a)))
                    .then_with(|| a.check.cmp(&b.check))
            });
            report.within = count(plan.queued.len());
            report.after = count(plan.nightly.len());
            report.after_billions = plan
                .nightly
                .iter()
                .filter_map(|c| scores.record(&c.check)?.share)
                .map(|s| s.seconds * budget.rate)
                .sum();
        }
        asked = plan.recheck.iter().chain(&plan.queued).copied().collect();
        let mut families = HashSet::new();
        let mut costs = Vec::with_capacity(asked.len());
        for (index, check) in asked.iter().enumerate() {
            // A newly listed check without a history row still has to consume
            // capacity. Estimate one CPU second until the hub measures its cost.
            let cost = scores.record(&check.check).map_or(budget.rate, |record| {
                if let Some(share) = record.share {
                    return share.seconds * budget.rate;
                }
                let run = record
                    .history
                    .as_ref()
                    .map_or(record.family_median_cost, |history| history.median_cost);
                let startup = if families.insert(&check.family) {
                    record.family_startup.billions(budget.rate)
                } else {
                    0.0
                };
                run.billions(budget.rate) + startup
            });
            let cost = if cost > 0.0 { cost } else { budget.rate };
            costs.push(cost);
            if index < plan.recheck.len() {
                report.forced_billions += cost;
            } else {
                report.within_billions += cost;
            }
        }
        if self.train.is_some() && ctx.config.train.full_validation() {
            self.spread_train_slice(
                ctx,
                &mut plan.queued,
                &mut costs[plan.recheck.len()..],
                budget.rate,
            );
        }
        let reply = self.request(
            ctx,
            Command::Reserve {
                commit: tip.clone(),
                platform,
                checks: plan
                    .recheck
                    .iter()
                    .chain(&plan.queued)
                    .zip(&costs)
                    .map(|(check, cost)| (check.check.clone(), cost / budget.rate))
                    .collect(),
            },
        )?;
        if reply.admitted == asked.len() {
            return Ok((Some(report), None));
        }
        // Consume only the granted prefix. Unadmitted misses stay required, so
        // this round can warm the cache but cannot silently promote the tip.
        let reason = reply.shortfall.ok_or_else(|| {
            Error::Conflict(format!(
                "unexpected reservation response for {tip} on {platform}"
            ))
        })?;
        let keep = reply.admitted;
        eprintln!(
            "ignite: the hub admitted {keep} of {} checks at {tip}: {reason}",
            asked.len()
        );
        plan.queued
            .truncate(keep.saturating_sub(plan.recheck.len()));
        plan.recheck.truncate(keep);
        report.within = count(plan.queued.len());
        report.forced = count(plan.recheck.len());
        report.forced_billions = costs[..plan.recheck.len()].iter().sum();
        report.within_billions = costs[plan.recheck.len()..keep].iter().sum();
        report.after += count(costs.len() - keep);
        report.after_billions += costs[keep..].iter().sum::<f64>();
        Ok((Some(report), Some(reason)))
    }
}

/// The hub's scores of one round's checks: the product-catch probability over the areas the
/// round's commits touch, per cost.
pub(super) struct Scores {
    pub(super) scoring: crate::checks::Scoring,
    index: HashMap<CheckName, usize>,
}

impl Scores {
    pub(super) fn record(&self, check: &CheckName) -> Option<&GateCheck> {
        self.index.get(check).map(|&i| &self.scoring.checks[i])
    }

    /// The check's value, or zero while it has no share (family budgets are off).
    pub(super) fn value(&self, check: &TipCheck) -> f64 {
        self.record(&check.check)
            .and_then(|r| r.share)
            .map_or(0., |s| s.value)
    }

    /// Whether the family's `stage` leaves the check to the sweep after `master` moves.
    pub(super) fn after_master(&self, check: &TipCheck) -> bool {
        self.record(&check.check).is_some_and(|r| r.held)
    }
}

impl TipVerifier {
    /// Scores `checks` over the commits from `from` to `to`, or `None` when the hub's records
    /// cannot be read.
    pub(super) fn score(
        &self,
        ctx: &Context,
        from: &Commit,
        to: &Commit,
        checks: &[&TipCheck],
    ) -> Option<Scores> {
        let scoring = self.work.scoring(ctx, from, to, checks)?;
        let index = scoring
            .checks
            .iter()
            .enumerate()
            .map(|(i, record)| (record.check.clone(), i))
            .collect();
        Some(Scores { scoring, index })
    }
}

/// What a round knew about the checks it leaves without a verdict, to say why each is unrun.
pub(super) struct Left<'a> {
    /// Whether this machine can run some listed key of each check name.
    runnable: HashMap<&'a CheckName, bool>,
    unlisted: HashSet<&'a CheckName>,
    /// The checks with an open regression, whose repair ticket the hub names.
    regressions: HashSet<CheckName>,
    /// The candidate's shared CPU budget admitted only part of this machine's checks.
    exhausted: bool,
}

impl<'a> Left<'a> {
    pub(super) fn new(
        checks: &'a [TipCheck],
        unlisted: &'a [Unlisted],
        regressions: &HashSet<CheckName>,
        exhausted: bool,
    ) -> Self {
        let mut runnable = HashMap::new();
        for check in checks {
            *runnable.entry(&check.check).or_default() |= check.runnable;
        }
        Self {
            runnable,
            unlisted: unlisted.iter().map(|missing| &missing.name).collect(),
            regressions: regressions.clone(),
            exhausted,
        }
    }

    /// Why `check` has no result: it has no listing, this machine could run it but did not,
    /// or only another platform's verifier can pass it.
    fn unrun_cause(&self, check: &CheckName, host: &str) -> String {
        let why = if self.unlisted.contains(check) {
            "no listing".to_owned()
        } else {
            match self.runnable.get(check) {
                Some(true) if self.exhausted => {
                    format!("not run on {host}, past the candidate's CPU budget")
                }
                Some(true) => format!("not run on {host}"),
                Some(false) => "waiting for another platform's verifier".to_owned(),
                None => "not listed".to_owned(),
            }
        };
        format!("{NO_RESULT}{why}")
    }
}
