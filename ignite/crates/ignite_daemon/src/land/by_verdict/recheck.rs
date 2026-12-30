//! Checks that run on an overlapping replay before it takes the push lease.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde_json::json;

use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::protocol::hub::ResultKey;
use ignite_core::traits::Error;

use super::super::base::{ConfirmError, file_confirmed_failures, verify_superseded};
use super::super::comparison::{Compared, Question, Retry, fails_by_regression};
use super::super::env::CheckVerdict;
use super::super::evidence::{self, Passes};
use super::super::kept_tree::KeptTree;
use super::super::possibly_fixed::Doubted;
use super::super::publish::is_cloud;
use super::super::replies::{fleet_only_next, retry_regression_filing};
use super::super::verification::{FLEET_CHECKS, hold_next, questions};
use super::super::watch;
use super::held;
use super::in_tree::{Ran, TREE_WAIT_S};
use super::lines::{already_fails, does_not_compile};
use super::on_staging::{MovedTipCheck, OnStaging};
pub(super) use super::planned::Recheck;
use super::turn::Turns;
use super::{Landing, Rebased, Stop, line, short, stopped};
use crate::checks::verbs::render;
use crate::checks::{CheckRun, Excused, FleetQuestion, RunOptions, UnfiledRegression};
use crate::server::{Context, error_reply};
use crate::steps;

pub(super) enum Checked {
    /// The replay may be pushed: the reply's lines, the exact passes of the held checks, and the
    /// checks that passed on the replay.
    Ready(Vec<(String, String)>, Vec<ResultKey>, Vec<CheckName>),
    Moved(Commit),
    /// The pass ended before its recheck did, for this reason: the landing's turn was over (see
    /// [`super::turn`]), or `staging` moved (see `super::stale`).
    EndedEarly(String),
}

#[derive(Default)]
pub(super) struct ReplayRegressions {
    pub excused: Excused,
    pub unfiled: BTreeMap<CheckName, UnfiledRegression>,
}

impl Landing {
    /// Runs `recheck` on the replayed commit, and keeps its tree for the next pass when every
    /// check passed. It is what `reused`, the verdicts of earlier passes, leaves of `full`.
    /// `Ok(Err)` says why the pass ended first.
    #[allow(clippy::too_many_arguments)]
    fn replay_verdicts(
        &self,
        ctx: &Context,
        holder: &str,
        candidate: &Rebased,
        recheck: &Recheck<'_>,
        reused: &HashMap<CheckName, CheckVerdict>,
        full: &Recheck<'_>,
        options: &RunOptions,
        turns: &mut Turns,
        replay_s: &mut f64,
        more: bool,
    ) -> Result<Result<(Vec<CheckVerdict>, CheckRun), String>, Stop> {
        let head = &candidate.head;
        let skip: HashSet<CheckName> = reused.keys().chain(recheck.known.iter()).cloned().collect();
        let ran = self.verdicts_at(ctx, holder, candidate, head, recheck, &skip, options, turns)?;
        Ok(ran.map(|mut ran| {
            let before_s = *replay_s;
            *replay_s += ran.seconds;
            if !more {
                turns.note_recheck(*replay_s);
            }
            turns.remember_verdicts(&candidate.onto, &ran.verdicts, before_s);
            turns.remember_held(&candidate.onto, &ran.held, before_s + ran.held_s);
            super::turn::read::merge_reused(
                reused,
                &[full.checks, full.held].concat(),
                recheck.families,
                &mut ran.verdicts,
                &mut ran.reads,
            );
            // A turn may still end before its push, for a protected landing, and is then due again.
            let kept_for_turn = turns.has_turn() || turns.keeps_tree();
            let keep = more || kept_for_turn || self.trees.lends_only_tree();
            let passed = held::unproven(recheck.held, &ran.held).is_empty()
                && all_cleared(&full.judged(&ran.verdicts), full.left, &ran.verdicts);
            if passed {
                turns.note_reads(&candidate.onto, ran.reads);
            } else {
                turns.forget_reads();
            }
            if keep && passed {
                turns.kept.set(ran.tree);
            }
            (ran.verdicts, ran.held)
        }))
    }

    /// Runs the checks that failed on a replay at `commit`, the staging commit it was replayed
    /// onto, in a tree from [`Landing::wait_for_tree_until`]. Returns `Ok(None)` when comparison
    /// evidence arrives while waiting, otherwise the seconds they ran and the tree.
    fn run_at_base(
        &self,
        ctx: &Context,
        holder: &str,
        commit: &Commit,
        checks: &[CheckName],
        options: &RunOptions,
        settled: &mut dyn FnMut() -> bool,
    ) -> Result<Option<Ran>, Error> {
        let mut answered = false;
        let tree = self.wait_for_tree_until(ctx, holder, commit, &[], TREE_WAIT_S, |polls| {
            if polls > 0 && settled() {
                answered = true;
                return true;
            }
            false
        })?;
        if answered {
            return Ok(None);
        }
        let tree = tree.ok_or_else(|| Error::Conflict(self.tree_wait_timeout(TREE_WAIT_S)))?;
        let started = ctx.clock.now();
        let verdicts = self
            .gate
            .run_checks_and_families(ctx, &tree, checks, &[], None, options);
        let seconds = ctx.clock.now().seconds_since(started);
        Ok(Some(Ran {
            verdicts,
            held: CheckRun::default(),
            held_s: 0.0,
            seconds,
            reads: HashSet::new(),
            tree: KeptTree::new(self.trees.clone(), tree, commit.clone()),
        }))
    }

    /// Runs `recheck` on the replayed commit. A confirmed failure, or a build that fails, is
    /// compared with the candidate's parent so a failure already on staging goes to its own
    /// ticket. A failure ends the landing's turn before the comparison, except for a check that
    /// [`Landing::judge_on_staging`] compared first.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn check_replay(
        &self,
        ctx: &Context,
        holder: &str,
        candidate: &Rebased,
        recheck: &Recheck<'_>,
        options: &RunOptions,
        switch_on: &[CheckName],
        turns: &mut Turns,
    ) -> Result<Checked, Stop> {
        steps::step(format!("checking replay {}", short(&candidate.head)));
        let priority = &ctx.config.land.recheck_on_overlap;
        let (early, rest): (Vec<_>, Vec<_>) = recheck.checks.iter().cloned().partition(|check| {
            priority.contains(check)
                && !recheck.held.contains(check)
                && !recheck
                    .families
                    .iter()
                    .any(|family| *family == check.family())
        });
        let mut replay_s = 0.0;
        if early.is_empty()
            || rest.is_empty() && recheck.families.is_empty() && recheck.held.is_empty()
        {
            return self.check_replay_part(
                ctx,
                holder,
                candidate,
                recheck,
                options,
                switch_on,
                turns,
                &mut replay_s,
                false,
            );
        }

        // Compare failures from the cheap checks with staging before deciding whether the
        // rest can run. A check already failing there can be excused by the usual comparison.
        let (early_repairs, rest_repairs): (Vec<_>, Vec<_>) = recheck
            .repairs
            .iter()
            .cloned()
            .partition(|check| early.contains(check));
        let first = Recheck {
            checks: &early,
            repairs: &early_repairs,
            families: &[],
            held: &[],
            ..*recheck
        };
        let first = self.check_replay_part(
            ctx,
            holder,
            candidate,
            &first,
            options,
            switch_on,
            turns,
            &mut replay_s,
            true,
        )?;
        let Checked::Ready(mut lines, mut passes, mut cleared) = first else {
            return Ok(first);
        };
        let rest = Recheck {
            checks: &rest,
            repairs: &rest_repairs,
            ..*recheck
        };
        match self.check_replay_part(
            ctx,
            holder,
            candidate,
            &rest,
            options,
            switch_on,
            turns,
            &mut replay_s,
            false,
        )? {
            Checked::Ready(rest_lines, rest_passes, rest_cleared) => {
                lines.extend(rest_lines);
                passes.extend(rest_passes);
                cleared.extend(rest_cleared);
                Ok(Checked::Ready(lines, passes, cleared))
            }
            ended => Ok(ended),
        }
    }

    #[allow(clippy::too_many_arguments, clippy::too_many_lines)]
    fn check_replay_part(
        &self,
        ctx: &Context,
        holder: &str,
        candidate: &Rebased,
        recheck: &Recheck<'_>,
        options: &RunOptions,
        switch_on: &[CheckName],
        turns: &mut Turns,
        replay_s: &mut f64,
        more: bool,
    ) -> Result<Checked, Stop> {
        let replay_options = RunOptions {
            verb: "replay".into(),
            ..options.clone()
        };
        let options = &replay_options;
        let doubted = turns.doubted.clone();
        let ticket = options.ticket.as_ref();
        let must_pass = [recheck.repairs, switch_on];
        let mut known_candidates = recheck.checks.to_vec();
        for key in &turns.fails_on_staging {
            if recheck.covers(&key.check) && !known_candidates.contains(&key.check) {
                known_candidates.push(key.check.clone());
            }
        }
        let open = self.known_on_replay(ctx, candidate, ticket, &known_candidates, &must_pass);
        turns
            .fails_on_staging
            .retain(|key| !open.contains_key(&key.check));
        let mut left = recheck.checks.to_vec();
        left.retain(|check| !open.contains_key(check));
        let recheck = &Recheck {
            checks: &left,
            ..*recheck
        };
        let OnStaging {
            verdicts: first,
            mut regressions,
            mut known,
            mut lines,
        } = match self
            .judge_on_staging(ctx, holder, candidate, recheck, options, switch_on, turns)?
        {
            Ok(first) => first,
            Err(ended) => return Ok(ended),
        };
        for check in open.keys() {
            if !known.contains(check) {
                known.push(check.clone());
            }
        }
        lines.extend(
            open.iter()
                .map(|(check, ticket)| already_fails(check, ticket)),
        );
        turns.forget_times(known.iter());
        let mut left = recheck.checks.to_vec();
        left.retain(|check| !known.contains(check));
        let reused = turns.valid_verdicts(ctx, self.gate.as_ref(), &candidate.onto);
        let (proven, owed) = held::settled(turns, recheck.held);
        let orig_checks = left.clone();
        left.retain(|check| !reused.contains_key(check));
        let full_recheck = Recheck {
            checks: &orig_checks,
            known: &known,
            ..*recheck
        };
        let recheck = &Recheck {
            checks: &left,
            known: &known,
            held: &owed,
            ..*recheck
        };
        if recheck.is_empty() {
            if !more {
                turns.note_recheck(*replay_s);
                if !turns.keeps_tree() && !self.trees.lends_only_tree() {
                    turns.kept.free();
                }
            }
            if !orig_checks.is_empty() || !proven.is_empty() {
                let answered = orig_checks.iter().chain(full_recheck.held);
                let reads: HashSet<String> = answered
                    .filter_map(|check| reused.get(check))
                    .flat_map(|verdict| verdict.inputs.iter().cloned())
                    .collect();
                turns.note_reads(&candidate.onto, reads);
                lines.push(line(
                    "recheck",
                    format!(
                        "{} passed on {}",
                        full_recheck.describe(),
                        short(&candidate.head)
                    ),
                ));
            }
            return Ok(Checked::Ready(lines, proven, orig_checks));
        }
        let (replay, held) = match self.replay_verdicts(
            ctx,
            holder,
            candidate,
            recheck,
            &reused,
            &full_recheck,
            options,
            turns,
            replay_s,
            more,
        )? {
            Ok(replay) => replay,
            Err(why) => return Ok(Checked::EndedEarly(why)),
        };
        let recheck = &full_recheck;
        // What such a check does on `staging` decides nothing, so it is not compared.
        let unproven = held::unproven(&owed, &held);
        if !unproven.is_empty() {
            let failed = unproven.iter().filter(|(_, o, _)| *o == Outcome::Fail);
            let failed: Vec<_> = failed.map(|(check, ..)| (*check).clone()).collect();
            self.gate.gate_history(options, &failed, &[]);
            let next = held::next(&unproven);
            return Err(refused(candidate, unproven, next));
        }
        let held = [proven, held::passes(&owed, &held)].concat();
        if !recheck.repairs.is_empty() {
            super::super::recovery::require_passes(recheck.repairs, &replay)?;
        }
        let checks = &recheck.judged(&replay);
        if all_cleared(checks, recheck.left, &replay) {
            lines.push(line(
                "recheck",
                format!(
                    "{} passed on {}",
                    recheck.describe(),
                    short(&candidate.head)
                ),
            ));
            return Ok(Checked::Ready(lines, held, checks.clone()));
        }

        turns.end();
        let failed: Vec<_> = checks
            .iter()
            .filter(|check| verdict(&replay, check) == Some(Outcome::Fail))
            .cloned()
            .collect();
        let uncompared: Vec<_> = failed
            .iter()
            .filter(|check| !first.iter().any(|verdict| verdict.check == **check))
            .cloned()
            .collect();
        let moved_check = MovedTipCheck {
            failed: &failed,
            uncompared: &uncompared,
            first: &first,
            replay: &replay,
            must_pass: &must_pass,
        };
        let mut compared_in = None;
        let compared = if uncompared.is_empty() {
            Ok(Compared::default())
        } else if let Some(moved) =
            self.settled_at_moved_tip(ctx, candidate, ticket, moved_check)?
        {
            match moved {
                Ok(compared) => Ok(compared),
                Err(ended) => return Ok(ended),
            }
        } else {
            steps::step(format!("comparing with staging {}", short(&candidate.onto)));
            // A check that does not compile with the change is not excused by a regression.
            let inputs: Vec<_> = replay.iter().filter_map(|v| v.failed_key.clone()).collect();
            let question = Question {
                express: None,
                onto: &candidate.onto,
                ticket,
                checks: &uncompared,
                refuses_regression: &|check| build_failed(&replay, check),
                waits: true,
                passes: Passes::After(recheck.gated_on),
                retry: Some(Retry {
                    options,
                    inputs: &inputs,
                }),
            };
            // A landing that conflicts by now gains nothing from a build of `staging`.
            let compare = || {
                self.compare_once(ctx, &question, |left, settled| {
                    let holder = format!("{holder}:replay");
                    let Some(ran) =
                        self.run_at_base(ctx, &holder, &candidate.onto, left, options, settled)?
                    else {
                        return Ok(super::super::comparison::RunOutcome::Settled);
                    };
                    // With checks left over, the landing may wait for the one that compares them,
                    // which may itself wait for a tree. So this one is freed now.
                    compared_in = (left.len() == uncompared.len()).then_some(ran.tree);
                    turns.note_on_staging(ran.seconds);
                    Ok(super::super::comparison::RunOutcome::Ran(ran.verdicts))
                })
            };
            let onto = &candidate.onto;
            match watch::while_unsettled(ctx, recheck.source, onto, &|| None, compare) {
                Ok(compared) => compared,
                Err((settled, _)) => {
                    let tip = self.confirmed(ctx, recheck.source, settled)?;
                    return Ok(Checked::Moved(tip));
                }
            }
        };
        if steps::stop_requested() {
            return Err(stopped());
        }
        if let Ok(Compared { passed, .. }) = &compared
            && !passed.is_empty()
        {
            self.gate.gate_history(options, &failed, &[]);
            return Err(refused_unbuilt(candidate, passed, &replay));
        }
        let baseline = compared.map(|mut compared| {
            let known = compared.known.keys().map(fails_by_regression);
            compared.verdicts.extend(known);
            regressions.excused.extend(compared.known);
            [first, compared.verdicts].concat()
        });
        for result in replay.iter().filter(|v| v.outcome == Outcome::Fail) {
            if baseline.iter().flatten().any(|base| {
                base.check == result.check
                    && base.different_diagnostics(self.gate.as_ref(), Some(&result.output))
            }) {
                self.gate.gate_history(options, &failed, &[]);
                return Err(refused(
                    candidate,
                    [(&result.check, Outcome::Fail, result.output.clone())],
                    "the diagnostics differ from staging. Fix the new failure and land again",
                ));
            }
        }
        let tip = ctx
            .git
            .tip(&ctx.config.repository.staging)
            .map_err(|error| Box::new(error_reply(&error)))?;
        let confirmed: Vec<_> = baseline
            .iter()
            .flatten()
            .filter(|result| result.outcome == Outcome::Fail)
            .collect();
        // A check that passes on `staging` and fails on the replay, or whose failure on `staging`
        // the hub has answered for, refuses the landing wherever the tip is now.
        let mut settled: Vec<_> = failed
            .iter()
            .filter(|check| {
                regressions.excused.contains_key(*check)
                    || regressions.unfiled.contains_key(*check)
                    || baseline.iter().flatten().any(|base| {
                        base.check == **check
                            && matches!(base.outcome, Outcome::Pass | Outcome::Flaky)
                    })
            })
            .cloned()
            .collect();
        // Keeps the failures that `staging` shares for the next pass, which runs them there first,
        // and the tree they ran in, if that pass is the landing's turn.
        let mut lose = |tip: Commit| {
            for key in replay.iter().filter_map(|v| v.failed_key.as_ref()) {
                if confirmed.iter().any(|v| v.check == key.check) {
                    turns.fails_on_staging.retain(|k| k.check != key.check);
                    turns.fails_on_staging.push(key.clone());
                }
            }
            if let Some(tree) = compared_in.take().filter(|_| turns.keeps_tree()) {
                turns.kept.set(tree);
            }
            Ok(Checked::Moved(tip))
        };
        let moved = tip != candidate.onto;
        if moved && settled.is_empty() {
            // A cloud landing cannot leave a check out until the fleet verifies it, and the hub
            // answers superseded reports at any newer tip. Asking now avoids another pass that
            // rebuilds staging and the replay only to ask the same question.
            if is_cloud(ctx)
                && !failed.is_empty()
                && checks
                    .iter()
                    .all(|check| failed.contains(check) || is_cleared(check, recheck.left, &replay))
                && confirmed
                    .iter()
                    .all(|v| !v.inputs.is_empty() && !v.build_failed)
                && failed
                    .iter()
                    .all(|check| confirmed.iter().any(|v| v.check == *check))
                && let Some(answers) = verify_superseded(
                    ctx,
                    &candidate.onto,
                    &confirmed,
                    replay.iter().filter_map(|v| v.failed_key.as_ref()),
                )
            {
                settled.extend(answers.keys().cloned());
                regressions.unfiled.extend(answers);
            } else {
                return lose(tip);
            }
        }
        let existing: Vec<_> = confirmed
            .iter()
            .map(|verdict| verdict.check.clone())
            .collect();
        self.gate.gate_history(options, &failed, &existing);
        let unfiled: Vec<_> = confirmed
            .iter()
            .copied()
            .filter(|verdict| !settled.contains(&verdict.check))
            .collect();
        let mut judged = checks;
        if moved {
            judged = &settled;
        } else if !unfiled.is_empty() {
            let keys = replay
                .iter()
                .filter_map(|verdict| verdict.failed_key.as_ref());
            match file_regressions(ctx, &candidate.onto, &unfiled, keys, &doubted)? {
                Ok(answered) => {
                    regressions.excused.extend(answered.excused);
                    regressions.unfiled.extend(answered.unfiled);
                }
                Err(tip) if settled.is_empty() => return lose(tip),
                Err(_) => judged = &settled,
            }
        }
        report_recheck(
            candidate,
            judged,
            recheck.left,
            &replay,
            &baseline,
            &regressions,
            options,
            switch_on,
            lines,
        )
        .map(|lines| Checked::Ready(lines, held, cleared_checks(checks, recheck.left, &replay)))
    }
}

/// Files `failing`, which fail at the staging commit `onto`. `Ok(Err)` is the new tip when
/// `staging` moved in a way that may have fixed one of them.
pub(super) fn file_regressions<'a>(
    ctx: &Context,
    onto: &Commit,
    failing: &[&CheckVerdict],
    candidate_keys: impl Iterator<Item = &'a ResultKey>,
    doubted: &Doubted,
) -> Result<Result<ReplayRegressions, Commit>, Stop> {
    let mut excused = Excused::new();
    let filed = file_confirmed_failures(ctx, onto, failing, candidate_keys, doubted, &mut excused);
    match filed {
        Ok(unfiled) => Ok(Ok(ReplayRegressions { excused, unfiled })),
        Err(ConfirmError::Moved(tip)) => Ok(Err(tip)),
        Err(ConfirmError::TipError(error)) => Err(Box::new(error_reply(&error))),
    }
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // Compare and report each replay outcome.
fn report_recheck(
    candidate: &Rebased,
    checks: &[CheckName],
    left: &[CheckName],
    replay: &[CheckVerdict],
    baseline: &Result<Vec<CheckVerdict>, Error>,
    regressions: &ReplayRegressions,
    options: &RunOptions,
    switch_on: &[CheckName],
    mut lines: Vec<(String, String)>,
) -> Result<Vec<(String, String)>, Stop> {
    let mut failures = Vec::new();
    let mut needs_rebase = false;
    let mut fleet_only = false;
    for check in checks {
        let result = replay.iter().find(|result| result.check == *check);
        if result.is_none() && left.contains(check) {
            lines.push(line(
                "recheck",
                format!("{check} no longer exists on {}", short(&candidate.head)),
            ));
            continue;
        }
        let outcome = verdict(replay, check).unwrap_or(Outcome::Incomplete);
        let reason = match outcome {
            Outcome::Pass | Outcome::Flaky => {
                lines.push(line(
                    "recheck",
                    format!("{check} passed on {}", short(&candidate.head)),
                ));
                continue;
            }
            Outcome::Fail => match baseline.as_ref().map(|base| verdict(base, check)) {
                // Keep the existing exception when the staging build also fails.
                Ok(Some(Outcome::Fail)) if build_failed(baseline.iter().flatten(), check) => {
                    lines.push(does_not_compile(check, &candidate.onto));
                    continue;
                }
                Ok(Some(Outcome::Pass | Outcome::Flaky)) => {
                    needs_rebase = true;
                    format!("passes on staging {}", short(&candidate.onto))
                }
                Ok(Some(Outcome::Fail)) if result.is_some_and(|v| v.build_failed) => {
                    needs_rebase = true;
                    format!("build succeeds on staging {}", short(&candidate.onto))
                }
                Ok(Some(Outcome::Fail)) => match regressions.excused.get(check) {
                    Some(ticket)
                        if options.ticket.as_ref() != Some(ticket)
                            && !switch_on.contains(check) =>
                    {
                        lines.push(already_fails(check, ticket));
                        continue;
                    }
                    Some(_) => {
                        needs_rebase = true;
                        "the landing must pass this check to resolve its regression".to_owned()
                    }
                    None => match regressions.unfiled.get(check) {
                        // The check fails at the tip in this container too and passes there
                        // on the fleet: the failure is the container's, not the change's.
                        Some(UnfiledRegression::Passed) => {
                            fleet_only = true;
                            format!(
                                "fails on staging {} in this container too. {}",
                                short(&candidate.onto),
                                UnfiledRegression::Passed
                            )
                        }
                        Some(problem) => format!("the check already fails on staging. {problem}"),
                        None => "the staging regression could not be filed".to_owned(),
                    },
                },
                Ok(Some(Outcome::Incomplete) | None) => {
                    format!(
                        "has no conclusive result on staging {}",
                        short(&candidate.onto)
                    )
                }
                Err(error) => format!("could not compare with staging: {error}"),
            },
            Outcome::Incomplete => "the replay check did not complete".to_owned(),
        };
        let output = result.map_or("", |result| result.output.as_str());
        let message = if output.is_empty() {
            reason
        } else {
            format!("{reason}\n{output}")
        };
        failures.push((check, outcome, message));
    }
    if failures.is_empty() {
        return Ok(lines);
    }
    let unresolved = regressions
        .unfiled
        .values()
        .any(|problem| *problem != UnfiledRegression::Passed);
    if !needs_rebase && let Some(waits) = fleet_questions(&failures, regressions) {
        return Err(refused_for_fleet(candidate, failures, &waits));
    }
    let retry = retry_regression_filing(regressions.unfiled.values());
    let next = match (needs_rebase, !unresolved) {
        (false, true) if fleet_only => fleet_only_next(),
        (true, true) => {
            "test and fix the check with the staging changes, then run ignite land again".to_owned()
        }
        (true, false) => {
            format!("test and fix the new failures with the staging changes, then {retry}")
        }
        (false, false) => retry.to_owned(),
        (false, true) => {
            "run ignite land again. If the replay check remains unresolved, release with its output"
                .to_owned()
        }
    };
    Err(refused(candidate, failures, &next))
}

/// The refusal of a replay for `passed`, checks that passed on `staging` after the gate's base.
#[allow(clippy::unnecessary_box_returns)]
fn refused_unbuilt(
    candidate: &Rebased,
    passed: &[evidence::PassedBefore],
    replay: &[CheckVerdict],
) -> Stop {
    let failures = passed.iter().map(|p| {
        let ran = replay.iter().find(|v| v.check == p.check);
        let output = ran.map_or("", |v| v.output.as_str());
        let place = p.place();
        let message = format!("passed on staging {place}, which was not built again\n{output}");
        (&p.check, Outcome::Fail, message)
    });
    refused(candidate, failures, evidence::NEXT)
}

/// What the fleet still has to answer when nothing else refuses the replay, each with the request
/// it waits on.
fn fleet_questions(
    failures: &[(&CheckName, Outcome, String)],
    regressions: &ReplayRegressions,
) -> Option<Vec<FleetQuestion>> {
    questions(failures.iter().map(|(check, outcome, _)| {
        (*outcome == Outcome::Fail)
            .then(|| regressions.unfiled.get(*check))
            .flatten()
    }))
}

/// The refusal of a replay that waits only for the fleet to answer `waits`. The landing waits
/// for that itself first (see [`super::super::verification`]).
#[allow(clippy::unnecessary_box_returns)]
fn refused_for_fleet(
    candidate: &Rebased,
    failures: Vec<(&CheckName, Outcome, String)>,
    waits: &[FleetQuestion],
) -> Stop {
    let blocker = waits.iter().find_map(|asked| asked.report.waiting.as_ref());
    let next = blocker.map_or_else(|| "run ignite land again".to_owned(), hold_next);
    let mut refusal = refused(candidate, failures, &next);
    if let Some(json) = &mut refusal.json {
        json[FLEET_CHECKS] = json!(waits);
    }
    refusal
}

/// Whether `check` passed, was flaky, or was left to the replay from an older base and no longer
/// exists on the replay commit (absent from `verdicts`, which only omits checks whose family
/// listed cleanly without them).
fn is_cleared(check: &CheckName, left: &[CheckName], verdicts: &[CheckVerdict]) -> bool {
    match verdict(verdicts, check) {
        Some(Outcome::Pass | Outcome::Flaky) => true,
        None => left.contains(check),
        Some(Outcome::Fail | Outcome::Incomplete) => false,
    }
}

/// Whether every one of `checks` passed, was flaky, or was retired from `left` in `verdicts`.
fn all_cleared(checks: &[CheckName], left: &[CheckName], verdicts: &[CheckVerdict]) -> bool {
    checks.iter().all(|check| is_cleared(check, left, verdicts))
}

/// The checks among `checks` that passed, were flaky, or were retired from `left` in `verdicts`.
fn cleared_checks(
    checks: &[CheckName],
    left: &[CheckName],
    verdicts: &[CheckVerdict],
) -> Vec<CheckName> {
    checks
        .iter()
        .filter(|check| is_cleared(check, left, verdicts))
        .cloned()
        .collect()
}

/// The refusal of a landing whose recheck could not run because of `error`.
#[allow(clippy::unnecessary_box_returns)]
pub(super) fn not_run(candidate: &Rebased, recheck: &Recheck<'_>, error: &str) -> Stop {
    refused(
        candidate,
        recheck
            .planned()
            .iter()
            .map(|check| (check, Outcome::Incomplete, error.to_owned())),
        "run ignite land again",
    )
}

/// The outcome of `check` among `verdicts`. A check left incomplete by a failed build counts as
/// failed: for a build family that is the code not compiling, the failure the replay looks for.
fn verdict(verdicts: &[CheckVerdict], check: &CheckName) -> Option<Outcome> {
    verdicts.iter().find(|v| v.check == *check).map(|v| {
        if v.build_failed {
            Outcome::Fail
        } else {
            v.outcome
        }
    })
}

/// Whether `check` was left incomplete by a failed build in `verdicts`.
pub(super) fn build_failed<'a>(
    verdicts: impl IntoIterator<Item = &'a CheckVerdict>,
    check: &CheckName,
) -> bool {
    verdicts
        .into_iter()
        .any(|v| v.check == *check && v.build_failed)
}

#[allow(clippy::unnecessary_box_returns)]
fn refused<'a>(
    candidate: &Rebased,
    failures: impl IntoIterator<Item = (&'a CheckName, Outcome, String)>,
    next: &str,
) -> Stop {
    let mut lines = vec![line(
        "failed",
        format!(
            "replay {} onto staging {} was not pushed",
            short(&candidate.head),
            short(&candidate.onto)
        ),
    )];
    let failures: Vec<_> = failures
        .into_iter()
        .map(|(check, outcome, message)| {
            let label = if outcome == Outcome::Fail {
                "failed"
            } else {
                "incomplete"
            };
            lines.push(line(label, format!("{check}: {message}")));
            json!({ "check": check, "outcome": outcome, "message": message })
        })
        .collect();
    lines.push(line("next", next));
    Box::new(Reply {
        exit: Exit::CheckFailed,
        text: render(&lines),
        json: Some(json!({"failures": failures, "next": next})),
        handle: None,
    })
}
