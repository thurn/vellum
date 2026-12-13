//! Candidate checks share one fleet allowance. All misses, including build checks,
//! retries of cached failures and checks with a regression, need a reservation.
//! Estimates use the same median check cost and one startup per family as the gate.

use super::{TipCheck, TipRun, TipVerifier, run_plan::RunPlan, verdict, verify::count};
use crate::server::Context;
use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::{Outcome, hub::ResultKey};
use ignite_core::tipround::{RoundBudget, candidate_budget, shared::Command};
use ignite_core::traits::{Error, Result};
use std::collections::{HashMap, HashSet};

impl TipVerifier {
    pub(super) fn begin_attempt(&mut self, ctx: &Context, tip: &Commit) -> Result<()> {
        self.attempt = None;
        self.displaced_catches.clear();
        if let Some(platform) = self.canonical_platform(ctx) {
            let reply = ctx.hub.candidate_round(&Command::Begin {
                commit: tip.clone(),
                platform,
            })?;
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
        ctx.hub.candidate_round(&Command::Attempt {
            serial,
            request: Box::new(request),
        })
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

    pub(super) fn finish_candidate(
        &self,
        ctx: &Context,
        tip: &Commit,
        broken_build: bool,
        failed: &[&TipCheck],
        waiting: &[CheckName],
        verdicts: &HashMap<ResultKey, TipRun>,
    ) -> Result<()> {
        use ignite_core::tipround::shared::Obstacle;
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
        let green = broken_build
            && ctx
                .config
                .repository
                .green
                .as_ref()
                .is_some_and(|name| ctx.git.tip(name).is_ok_and(|sha| &sha == tip));
        let mut obstacles = Vec::new();
        for check in failed.iter().filter(|c| c.runnable) {
            let cause = if check.is_build() {
                "build failure"
            } else {
                "failed check"
            };
            obstacles.push(Obstacle {
                check: check.check.clone(),
                cause: cause.to_owned(),
                inputs: check.inputs.to_vec(),
                broken_green: green && check.is_build() && self.reverted.is_empty(),
                infrastructure: false,
                repair: None,
            });
        }
        // A budget shortfall can leave most of a large family waiting. Index
        // the results once instead of searching the whole round for each name.
        let mut by_name = HashMap::new();
        for run in verdicts.values() {
            by_name.entry(&run.check).or_insert(run);
        }
        for check in waiting {
            let run = by_name.get(check);
            let build = run.and_then(|r| r.build.as_ref());
            let reason = run.and_then(|r| r.reason.as_ref());
            let cause = match (build, reason) {
                (Some(product), _) => {
                    format!("machine build failure for {product} on {}", self.host)
                }
                (_, Some(reason)) => format!("incomplete on {} ({reason:?})", self.host),
                _ => ignite_core::tipround::shared::MISSING_RESULT.to_owned(),
            };
            obstacles.push(Obstacle {
                check: check.clone(),
                cause,
                inputs: Vec::new(),
                broken_green: false,
                infrastructure: build.is_some()
                    || matches!(
                        reason,
                        Some(
                            ignite_core::protocol::hub::IncompleteReason::BuildFailed
                                | ignite_core::protocol::hub::IncompleteReason::CannotRun
                                | ignite_core::protocol::hub::IncompleteReason::Hung
                        )
                    ),
                repair: None,
            });
        }
        self.request(
            ctx,
            Command::Blocked {
                commit: tip.clone(),
                platform,
                broken_build,
                obstacles,
            },
        )?;
        Ok(())
    }

    /// A denied reservation never counts as a passing check. Report the unmet
    /// obligation and let a fresh cut try again with any new exact cache hits.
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
        plan.recheck.extend(
            plan.queued
                .extract_if(.., |c| self.displaced_catches.contains(&c.check)),
        );
        plan.recheck
            .sort_by_key(|c| !self.displaced_catches.contains(&c.check));
        let asked: Vec<_> = plan.recheck.iter().chain(&plan.queued).copied().collect();
        let mut report = RoundBudget {
            seconds: budget.seconds,
            rate: budget.rate,
            forced: count(plan.recheck.len()),
            within: count(plan.queued.len()),
            ..RoundBudget::default()
        };
        if asked.is_empty() {
            return Ok((Some(report), None));
        }
        let scoring = self.work.scoring(ctx, last, tip, &asked).ok_or_else(|| {
            Error::Conflict(format!(
                "cannot estimate the candidate check costs at {tip}"
            ))
        })?;
        let records: HashMap<_, _> = scoring
            .checks
            .iter()
            .map(|record| (&record.check, record))
            .collect();
        let mut families = HashSet::new();
        let mut costs = Vec::with_capacity(asked.len());
        for (index, check) in asked.iter().enumerate() {
            // A newly listed check without a history row still has to consume
            // capacity. Estimate one CPU second until the hub measures its cost.
            let cost = records.get(&check.check).map_or(budget.rate, |record| {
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
        let reply = self.request(
            ctx,
            Command::Reserve {
                commit: tip.clone(),
                platform,
                checks: asked
                    .iter()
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
        plan.queued
            .truncate(keep.saturating_sub(plan.recheck.len()));
        plan.recheck.truncate(keep);
        report.within = count(plan.queued.len());
        report.forced = count(plan.recheck.len());
        report.forced_billions = costs[..plan.recheck.len()].iter().sum();
        report.within_billions = costs[plan.recheck.len()..keep].iter().sum();
        report.after = count(costs.len() - keep);
        report.after_billions = costs[keep..].iter().sum();
        Ok((Some(report), Some(reason)))
    }
}
