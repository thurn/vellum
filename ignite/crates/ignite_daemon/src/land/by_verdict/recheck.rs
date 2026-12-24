//! Checks that run on an overlapping replay before it takes the push lease.

use std::collections::BTreeMap;

use serde_json::json;

use ignite_core::ids::{CheckName, Commit, TicketId};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::protocol::hub::{BaselineFailure, ResultKey};
use ignite_core::traits::Error;

use super::super::base::NO_FREE_TREE;
use super::super::base::{ConfirmError, file_confirmed_failures};
use super::super::both_sides::Sides;
use super::super::comparison::{Compared, Question, fails_by_regression};
use super::super::env::{CheckVerdict, GateTree, WaitGuard};
use super::super::evidence::{self, Passes};
use super::super::kept_tree::KeptTree;
use super::super::replies::{fleet_only_next, retry_regression_filing};
use super::super::verification::{FLEET_CHECKS, hold_next, questions};
use super::on_staging::OnStaging;
use super::turn::{self, Turns};
use super::{Landing, Rebased, Stop, line, short, stopped};
use crate::checks::verbs::render;
use crate::checks::{Excused, RunOptions, UnfiledRegression};
use crate::server::{Context, error_reply};
use crate::steps;

pub(super) enum Checked {
    Ready(Vec<(String, String)>),
    Moved(Commit),
    /// The landing's turn ended before the recheck did, for this reason (see [`super::turn`]).
    TurnOver(String),
}

/// What a replay runs again before it is pushed.
pub(super) struct Recheck<'a> {
    pub repairs: &'a [CheckName],
    /// `recheck_on_overlap`, when the ticket and the commits since its gated base change a
    /// common path, and the checks the gate left to the replay because they fail at its base.
    pub checks: &'a [CheckName],
    /// The families declared `builds = true` that the gate judged, when commits have landed
    /// since its base (`recheck_builds`). The gate compiled the change only on its base, so
    /// these say whether it still compiles with what landed since.
    pub families: &'a [String],
    /// What the change and the commits landed since its gated base edit. Of `families`, only
    /// the checks whose inputs both touch run (see [`crate::land::both_sides`]).
    pub sides: &'a Sides,
    /// The checks this pass already found failing on the `staging` commit under the replay, so
    /// that their result on the replay decides nothing (see [`Landing::judge_on_staging`]).
    pub known: &'a [CheckName],
    /// The base of the gate, which did not fail these checks or found them failing there.
    pub gated_on: &'a Commit,
}

impl Recheck<'_> {
    pub(super) fn is_empty(&self) -> bool {
        self.checks.is_empty() && self.families.is_empty()
    }

    /// The configured checks, then every check of the families that the replay gave a verdict.
    fn judged(&self, replay: &[CheckVerdict]) -> Vec<CheckName> {
        let mut checks = self.checks.to_vec();
        for result in replay {
            if self.families.iter().any(|f| f == result.check.family())
                && !checks.contains(&result.check)
                && !self.known.contains(&result.check)
            {
                checks.push(result.check.clone());
            }
        }
        checks
    }

    /// The configured checks, then each family as `<family>:*`, for a replay that could not run.
    fn planned(&self) -> Vec<CheckName> {
        let families = self
            .families
            .iter()
            .filter_map(|family| CheckName::new(format!("{family}:*")).ok());
        self.checks.iter().cloned().chain(families).collect()
    }

    /// What the replay ran, for the `recheck` line: the configured checks by name and, of each
    /// family, the checks both sides touch.
    fn describe(&self) -> String {
        self.checks
            .iter()
            .map(|check| check.as_str().to_owned())
            .chain(
                self.families
                    .iter()
                    .map(|family| format!("the {family} checks the change and staging both touch")),
            )
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// The verdicts of a run, the seconds its checks ran, and the landing tree it ran in.
pub(super) type Ran = (Vec<CheckVerdict>, f64, KeptTree);

#[derive(Default)]
pub(super) struct ReplayRegressions {
    pub excused: Excused,
    pub unfiled: BTreeMap<CheckName, UnfiledRegression>,
}

/// How long a replay's recheck waits for a free landing tree before it gives up, and how often
/// it asks for one meanwhile.
///
/// The recheck ran in a landing tree leased at once, and when every landing tree was busy (two
/// on a machine, held by other landings' gates, tip rounds or prebuilds) it refused the landing
/// with "run ignite land again when a landing tree is free". In the three days to 2026-12-11 on
/// one machine, 81 of the 190 `ignite land` commands that landed nothing ended that way, and
/// one session ran `ignite land` 36 times in a row, each run rebasing and formatting again only
/// to find the trees still busy. A landing by verdict holds no landing tree of its own while it
/// rechecks (its gate runs in the ticket tree), so waiting here cannot deadlock two landings,
/// and the trees' holders free them within minutes. The landing waits as it waits for the
/// `staging` lease, and the bound only ends a wait on trees that something holds for good.
pub(in crate::land) const TREE_WAIT_S: f64 = 30.0 * 60.0;
const TREE_POLL_S: f64 = 15.0;

impl Landing {
    /// Runs `recheck` at `commit`, the replayed commit or the `staging` commit under it, in a
    /// landing tree: the tree kept from the pass before, or one it waits for. A turn without a
    /// kept tree ends first, so that the lease is not held for a cold build. Returns the tree
    /// and the seconds the checks ran. `Ok(Err)` says why the landing's turn ended first.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn verdicts_at(
        &self,
        ctx: &Context,
        holder: &str,
        candidate: &Rebased,
        commit: &Commit,
        recheck: &Recheck<'_>,
        options: &RunOptions,
        turns: &mut Turns,
    ) -> Result<Result<Ran, String>, Stop> {
        let holder = format!("{holder}:replay");
        // A cloud container's one tree is warm from the gate, whether or not a pass kept it.
        if !self.trees.lends_only_tree() {
            turns.needs_kept_tree();
        }
        let kept = turns.kept.take();
        let limit_s = if turns.has_turn() {
            turn::TREE_WAIT_S
        } else {
            TREE_WAIT_S
        };
        let ran = turns.limited(ctx, || {
            let replay = self
                .wait_for_tree(ctx, &holder, commit, recheck.families, limit_s)
                .map(|leased| {
                    let tree = leased?;
                    if let Some(kept) = kept {
                        kept.leased_again(&tree);
                    }
                    let started = ctx.clock.now();
                    let verdicts = self.gate.run_checks_and_families(
                        ctx,
                        &tree,
                        recheck.checks,
                        recheck.families,
                        Some(recheck.sides),
                        options,
                    );
                    let tree = KeptTree::new(self.trees.clone(), tree, commit.clone());
                    let seconds = ctx.clock.now().seconds_since(started);
                    Some((verdicts, seconds, tree))
                });
            if steps::stop_requested() {
                return Err(stopped());
            }
            replay.map_err(|error| not_run(candidate, recheck, &error.to_string()))
        })?;
        match ran {
            None => Ok(Err(turns.over_limit("recheck"))),
            Some(None) if turns.has_turn() => {
                turns.end();
                Ok(Err(format!(
                    "this landing's turn ended because {NO_FREE_TREE} within {limit_s:.0} seconds"
                )))
            }
            Some(None) => Err(not_run(
                candidate,
                recheck,
                &self.tree_wait_timeout(limit_s),
            )),
            Some(Some(ran)) => Ok(Ok(ran)),
        }
    }

    /// Runs `recheck` on the replayed commit, and keeps its tree for the next pass when every
    /// check passed. `Ok(Err)` says why the landing's turn ended first.
    fn replay_verdicts(
        &self,
        ctx: &Context,
        holder: &str,
        candidate: &Rebased,
        recheck: &Recheck<'_>,
        options: &RunOptions,
        turns: &mut Turns,
    ) -> Result<Result<Vec<CheckVerdict>, String>, Stop> {
        let head = &candidate.head;
        let ran = self.verdicts_at(ctx, holder, candidate, head, recheck, options, turns)?;
        Ok(ran.map(|(verdicts, seconds, tree)| {
            turns.note_recheck(seconds);
            let keep = turns.keeps_tree() || self.trees.lends_only_tree();
            if keep && all_passed(&recheck.judged(&verdicts), &verdicts) {
                turns.kept.set(tree);
            }
            verdicts
        }))
    }

    /// Leases a landing tree at `commit` for `families`, waiting up to `limit_s` seconds while
    /// every one is busy. `None` when none came free in that time; `Err` when the lease failed
    /// or the landing was stopped.
    pub(in crate::land) fn wait_for_tree(
        &self,
        ctx: &Context,
        holder: &str,
        commit: &Commit,
        families: &[String],
        limit_s: f64,
    ) -> Result<Option<GateTree>, Error> {
        let products = self.gate.family_products(families);
        let started = ctx.clock.now();
        let mut waiting = None;
        let mut guard = WaitGuard {
            trees: self.trees.as_ref(),
            holder,
            active: true,
        };
        loop {
            if steps::stop_requested() {
                return Err(Error::Conflict("the landing was stopped".to_owned()));
            }
            if let Some(tree) = self
                .trees
                .lease_landing_for_replay(holder, commit, &products)?
            {
                guard.active = false;
                return Ok(Some(tree));
            }
            if steps::stop_requested() {
                return Err(Error::Conflict("the landing was stopped".to_owned()));
            }
            let elapsed = ctx.clock.now().seconds_since(started);
            if elapsed >= limit_s {
                return Ok(None);
            }
            waiting.get_or_insert_with(|| steps::waiting("a free landing tree"));
            (self.pause)(TREE_POLL_S);
        }
    }

    pub(in crate::land) fn tree_wait_timeout(&self, elapsed: f64) -> String {
        let waited_s = elapsed.max(0.0).round() as u64;
        let minutes = waited_s / 60;
        let rem_s = waited_s % 60;
        let duration = if rem_s == 0 {
            format!("{minutes} minutes ({waited_s}s)")
        } else {
            format!("{minutes} minutes {rem_s} seconds ({waited_s}s)")
        };
        let holders = self.trees.landing_holders().unwrap_or_default();
        if holders.is_empty() {
            format!("{NO_FREE_TREE} after waiting {duration}")
        } else {
            format!(
                "{NO_FREE_TREE} after waiting {duration}; held by {}",
                holders.join(", ")
            )
        }
    }

    /// Runs the checks that failed on a replay at `commit`, the staging commit it was replayed
    /// onto, in a tree from [`Landing::wait_for_tree`]. Returns the seconds they ran and the tree.
    fn run_at_base(
        &self,
        ctx: &Context,
        holder: &str,
        commit: &Commit,
        checks: &[CheckName],
        options: &RunOptions,
    ) -> Result<Ran, Error> {
        let tree = self
            .wait_for_tree(ctx, holder, commit, &[], TREE_WAIT_S)?
            .ok_or_else(|| Error::Conflict(self.tree_wait_timeout(TREE_WAIT_S)))?;
        let started = ctx.clock.now();
        let verdicts = self
            .gate
            .run_checks_and_families(ctx, &tree, checks, &[], None, options);
        let seconds = ctx.clock.now().seconds_since(started);
        let tree = KeptTree::new(self.trees.clone(), tree, commit.clone());
        Ok((verdicts, seconds, tree))
    }

    /// Runs `recheck` on the replayed commit. A confirmed failure, or a build that fails, is
    /// compared with the candidate's parent so a failure already on staging goes to its own
    /// ticket. A failure ends the landing's turn before the comparison, except for a check that
    /// [`Landing::judge_on_staging`] compared first.
    #[allow(clippy::too_many_arguments, clippy::too_many_lines)]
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
        let replay_options = RunOptions {
            verb: "replay".into(),
            ..options.clone()
        };
        let options = &replay_options;
        let ticket = options.ticket.as_ref();
        let must_pass = [recheck.repairs, switch_on];
        let open = self.known_on_replay(ctx, candidate, ticket, recheck.checks, &must_pass);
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
            known,
            mut lines,
        } = match self
            .judge_on_staging(ctx, holder, candidate, recheck, options, switch_on, turns)?
        {
            Ok(first) => first,
            Err(ended) => return Ok(ended),
        };
        lines.extend(
            open.iter()
                .map(|(check, ticket)| already_fails(check, ticket)),
        );
        let mut left = recheck.checks.to_vec();
        left.retain(|check| !known.contains(check));
        let recheck = &Recheck {
            checks: &left,
            known: &known,
            ..*recheck
        };
        if recheck.is_empty() {
            turns.note_recheck(0.0);
            if !turns.keeps_tree() && !self.trees.lends_only_tree() {
                turns.kept.free();
            }
            return Ok(Checked::Ready(lines));
        }
        let replay = match self.replay_verdicts(ctx, holder, candidate, recheck, options, turns)? {
            Ok(replay) => replay,
            Err(why) => return Ok(Checked::TurnOver(why)),
        };
        if !recheck.repairs.is_empty() {
            super::super::recovery::require_passes(recheck.repairs, &replay)?;
        }
        let checks = &recheck.judged(&replay);
        if all_passed(checks, &replay) {
            lines.push(line(
                "recheck",
                format!(
                    "{} passed on {}",
                    recheck.describe(),
                    short(&candidate.head)
                ),
            ));
            return Ok(Checked::Ready(lines));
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
        let mut compared_in = None;
        let compared = if uncompared.is_empty() {
            Ok(Compared::default())
        } else {
            steps::step(format!("comparing with staging {}", short(&candidate.onto)));
            // A check that does not compile with the change is not excused by a regression.
            let question = Question {
                onto: &candidate.onto,
                ticket,
                checks: &uncompared,
                refuses_regression: &|check| build_failed(&replay, check),
                waits: true,
                passes: Passes::After(recheck.gated_on),
            };
            self.compare_once(ctx, &question, |left| {
                let holder = format!("{holder}:replay");
                let (ran, seconds, tree) =
                    self.run_at_base(ctx, &holder, &candidate.onto, left, options)?;
                // With checks left over, the landing may wait for the one that compares them,
                // which may itself wait for a tree. So this one is freed now.
                compared_in = (left.len() == uncompared.len()).then_some(tree);
                turns.note_on_staging(seconds);
                Ok(ran)
            })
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
        let settled: Vec<_> = failed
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
            return lose(tip);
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
            match file_regressions(ctx, &candidate.onto, &unfiled, keys)? {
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
            &replay,
            &baseline,
            &regressions,
            options,
            switch_on,
            lines,
        )
    }
}

/// Files `failing`, which fail at the staging commit `onto`. `Ok(Err)` is the new tip when
/// `staging` moved in a way that may have fixed one of them.
pub(super) fn file_regressions<'a>(
    ctx: &Context,
    onto: &Commit,
    failing: &[&CheckVerdict],
    candidate_keys: impl Iterator<Item = &'a ResultKey>,
) -> Result<Result<ReplayRegressions, Commit>, Stop> {
    let mut excused = Excused::new();
    match file_confirmed_failures(ctx, onto, failing, candidate_keys, &mut excused) {
        Ok(unfiled) => Ok(Ok(ReplayRegressions { excused, unfiled })),
        Err(ConfirmError::Moved(tip)) => Ok(Err(tip)),
        Err(ConfirmError::TipError(error)) => Err(Box::new(error_reply(&error))),
    }
}

/// The reply line of a check whose failure on `staging` has a ticket of its own.
pub(super) fn already_fails(check: &CheckName, ticket: &TicketId) -> (String, String) {
    line(
        "known",
        format!("{check} already fails on staging ({ticket})"),
    )
}

/// The reply line of a check that does not compile at the staging commit `onto`. The tip round
/// that finds it reverts the landing that broke it, so this landing is not held back meanwhile.
pub(super) fn does_not_compile(check: &CheckName, onto: &Commit) -> (String, String) {
    line(
        "known",
        format!("{check} does not compile on staging {} either", short(onto)),
    )
}

#[allow(clippy::too_many_arguments)]
fn report_recheck(
    candidate: &Rebased,
    checks: &[CheckName],
    replay: &[CheckVerdict],
    baseline: &Result<Vec<CheckVerdict>, Error>,
    regressions: &ReplayRegressions,
    options: &RunOptions,
    switch_on: &[CheckName],
    mut lines: Vec<(String, String)>,
) -> Result<Checked, Stop> {
    let mut failures = Vec::new();
    let mut needs_rebase = false;
    let mut fleet_only = false;
    for check in checks {
        let result = replay.iter().find(|result| result.check == *check);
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
                Ok(Some(Outcome::Fail)) if build_failed(baseline.iter().flatten(), check) => {
                    lines.push(does_not_compile(check, &candidate.onto));
                    continue;
                }
                Ok(Some(Outcome::Pass | Outcome::Flaky)) => {
                    needs_rebase = true;
                    format!("passes on staging {}", short(&candidate.onto))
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
        return Ok(Checked::Ready(lines));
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
) -> Option<Vec<BaselineFailure>> {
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
    waits: &[BaselineFailure],
) -> Stop {
    let blocker = waits.iter().find_map(|asked| asked.waiting.as_ref());
    let next = blocker.map_or_else(|| "run ignite land again".to_owned(), hold_next);
    let mut refusal = refused(candidate, failures, &next);
    if let Some(json) = &mut refusal.json {
        json[FLEET_CHECKS] = json!(waits);
    }
    refusal
}

/// Whether every one of `checks` passed, or was flaky, in `verdicts`.
fn all_passed(checks: &[CheckName], verdicts: &[CheckVerdict]) -> bool {
    checks.iter().all(|check| {
        matches!(
            verdict(verdicts, check),
            Some(Outcome::Pass | Outcome::Flaky)
        )
    })
}

/// The refusal of a landing whose recheck could not run because of `error`.
#[allow(clippy::unnecessary_box_returns)]
fn not_run(candidate: &Rebased, recheck: &Recheck<'_>, error: &str) -> Stop {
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
