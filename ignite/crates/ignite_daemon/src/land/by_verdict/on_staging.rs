//! The checks that a pass of a landing by verdict runs on the `staging` commit before its replay,
//! because an earlier pass found them failing there and lost the tip before it could file them.

use ignite_core::ids::{CheckName, Commit, TicketId};
use ignite_core::inputs::ChangedPaths;
use ignite_core::protocol::Outcome;

use super::super::base::verify_superseded;
use super::super::both_sides::Sides;
use super::super::comparison::{Compared, Question};
use super::super::env::{CheckVerdict, LandGate};
use super::super::evidence::Passes;
use super::super::possibly_fixed::Doubted;
use super::super::publish::is_cloud;
use super::lines::already_fails;
use super::recheck::{Checked, Recheck, ReplayRegressions, build_failed, file_regressions};
use super::turn::Turns;
use super::{Landing, Rebased, Stop, short};
use crate::checks::{Excused, RunOptions};
use crate::server::{Context, error_reply};
use crate::steps;

/// Replay failure details checked against a moved `staging` tip before comparing at the old base.
#[derive(Clone, Copy)]
pub(super) struct MovedTipCheck<'a> {
    pub failed: &'a [CheckName],
    pub uncompared: &'a [CheckName],
    pub first: &'a [CheckVerdict],
    pub replay: &'a [CheckVerdict],
    pub must_pass: &'a [&'a [CheckName]],
}

/// Checks settled from hub comparison evidence before the replay, with their reply lines.
type SettledBeforeReplay = (Vec<CheckName>, Vec<(String, String)>);

/// What a pass found on the `staging` commit under its replay before it ran the replay.
#[derive(Default)]
pub(super) struct OnStaging {
    pub verdicts: Vec<CheckVerdict>,
    pub regressions: ReplayRegressions,
    /// The checks that fail there and need no run on the replay, with a reply line for each.
    pub known: Vec<CheckName>,
    pub lines: Vec<(String, String)>,
}

impl Landing {
    /// Runs, on the `staging` commit under the replay, the checks of `recheck` that an earlier
    /// pass found failing there (see [`Turns::fails_on_staging`]), and files each one that still
    /// fails. A check that is filed needs no run on the replay. Any other runs there as well.
    ///
    /// A check that fails on `staging` too used to be compared only after it had failed on the
    /// replay, when the landing's turn had already ended. While `staging` moved during every
    /// comparison, no pass could file the regression, and the landing ran the same checks again
    /// on each new tip.
    ///
    /// In a cloud container the fleet has to verify such a failure before the landing can leave
    /// the check out, and the fleet does so at any newer tip. So the landing asks for that even
    /// when `staging` has moved, and needs no turn for it. On 2026-12-23 three cloud landings in
    /// a row held the lease for 36 minutes to file such a failure, and each could then only be
    /// refused. For the same reason a turn ends here when the failure has no repair ticket: only
    /// a pass of the check on the replay could still land the change.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn judge_on_staging(
        &self,
        ctx: &Context,
        holder: &str,
        candidate: &Rebased,
        recheck: &Recheck<'_>,
        options: &RunOptions,
        switch_on: &[CheckName],
        turns: &mut Turns,
    ) -> Result<Result<OnStaging, Checked>, Stop> {
        let onto = &candidate.onto;
        let ticket = options.ticket.as_ref();
        let must_pass = [recheck.repairs, switch_on];
        let (mut known, mut lines) = match self.settle_known_before_replay(
            ctx,
            candidate,
            ticket,
            recheck.checks,
            &must_pass,
            &turns.doubted,
        )? {
            Ok(settled) => settled,
            Err(ended) => return Ok(Err(ended)),
        };
        let mut checks = unanswered(ctx, self.gate.as_ref(), onto, recheck, switch_on, turns);
        // A previous pass kept only the candidate key. Compare both messages
        // after the replay, once the turn has ended.
        checks.retain(|check| !known.contains(check) && !self.gate.package_check(check));
        if checks.is_empty() {
            return Ok(Ok(OnStaging {
                known,
                lines,
                ..OnStaging::default()
            }));
        }
        steps::step(format!(
            "running {} at staging {} first, where an earlier pass found them failing",
            names(&checks),
            short(onto)
        ));
        // The hub was just asked for open regressions. In a turn the landing holds the lease, so
        // it reads another landing's verdict but never waits for one.
        let waits = !turns.has_turn();
        let run = |left: &[CheckName], settled: &mut dyn FnMut() -> bool| {
            self.run_on_staging(
                ctx, holder, candidate, onto, recheck, left, options, turns, settled,
            )
        };
        let changed = ctx.git.changed(&candidate.onto, &candidate.head).ok();
        let changed = changed.as_deref().map(ChangedPaths::new);
        let refuses = |check: &CheckName| {
            changed
                .as_ref()
                .is_none_or(|paths| self.gate.edits(check, paths))
        };
        let question = Question {
            express: None,
            onto,
            ticket,
            checks: &checks,
            refuses_regression: &refuses,
            waits,
            passes: Passes::Ignored,
            retry: None,
        };
        let compared = self.compare_once(ctx, &question, run);
        let (verdicts, held_open) = match compared {
            Ok(compared) => (compared.verdicts, compared.known),
            Err(Ok(over)) => return Ok(Err(over)),
            Err(Err(stop)) => return Err(stop),
        };
        let failing: Vec<_> = verdicts
            .iter()
            .filter(|verdict| verdict.outcome == Outcome::Fail)
            .collect();
        let mut regressions = if failing.is_empty() {
            ReplayRegressions::default()
        } else {
            let keys = turns.fails_on_staging.iter();
            match file_regressions(ctx, onto, &failing, keys, &turns.doubted)? {
                Ok(filed) => filed,
                Err(tip) => {
                    let keys = turns.fails_on_staging.iter();
                    match verify_superseded(ctx, onto, &failing, keys) {
                        Some(unfiled) => ReplayRegressions {
                            excused: Excused::new(),
                            unfiled,
                        },
                        None => return Ok(Err(Checked::Moved(tip, Vec::new()))),
                    }
                }
            }
        };
        regressions.excused.extend(held_open);
        if !regressions.unfiled.is_empty() {
            turns.end();
        }
        for check in checks {
            let filed = regressions.excused.get(&check);
            if let Some(ticket) = filed.filter(|ticket| options.ticket.as_ref() != Some(*ticket)) {
                lines.push(already_fails(&check, ticket));
            } else {
                // One that does not compile on `staging` still runs on the replay, whose own
                // compiler errors would otherwise go unseen.
                continue;
            }
            known.push(check);
        }
        Ok(Ok(OnStaging {
            verdicts,
            regressions,
            known,
            lines,
        }))
    }

    /// On a fleet landing, settles any check in `checks` that another landing's comparison
    /// already saw fail on `candidate.onto` (or an ancestor) before the replay builds anything.
    /// Returns the newly excused checks with their reply lines, or `Err(Checked::Moved)` if
    /// `staging` moved in a way that may have fixed one.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn settle_known_before_replay(
        &self,
        ctx: &Context,
        candidate: &Rebased,
        ticket: Option<&TicketId>,
        checks: &[CheckName],
        must_pass: &[&[CheckName]],
        doubted: &Doubted,
    ) -> Result<Result<SettledBeforeReplay, Checked>, Stop> {
        if is_cloud(ctx) || checks.is_empty() {
            return Ok(Ok((Vec::new(), Vec::new())));
        }
        let at_onto = self.known_failures_at(
            ctx,
            &candidate.onto,
            (&candidate.onto, &candidate.head),
            ticket,
            checks,
            &|check| must_pass.iter().any(|held| held.contains(check)),
        );
        if at_onto.settled.is_empty() {
            return Ok(Ok((Vec::new(), Vec::new())));
        }
        let failing: Vec<&CheckVerdict> = at_onto.settled.iter().collect();
        let filed =
            match file_regressions(ctx, &candidate.onto, &failing, std::iter::empty(), doubted)? {
                Ok(filed) => filed,
                Err(tip) => return Ok(Err(Checked::Moved(tip, Vec::new()))),
            };
        let mut known = Vec::new();
        let mut lines = Vec::new();
        for (check, reg_ticket) in filed.excused {
            if ticket != Some(&reg_ticket) {
                lines.push(already_fails(&check, &reg_ticket));
                known.push(check);
            }
        }
        Ok(Ok((known, lines)))
    }

    /// Before comparing `check.uncompared` at `candidate.onto`, checks whether `staging` has
    /// already moved to a newer tip where every check in `check.uncompared` is already held by an
    /// open regression or settled by another landing's comparison. Skipping the comparison at the
    /// stale `candidate.onto` avoids rebuilding `staging` for a pass that can only move on.
    pub(super) fn settled_at_moved_tip(
        &self,
        ctx: &Context,
        candidate: &Rebased,
        ticket: Option<&TicketId>,
        check: MovedTipCheck<'_>,
    ) -> Result<Option<Result<Compared, Checked>>, Stop> {
        let tip = ctx
            .git
            .tip(&ctx.config.repository.staging)
            .map_err(|error| Box::new(error_reply(&error)))?;
        if tip == candidate.onto {
            return Ok(None);
        }
        let first_passed = check.first.iter().any(|verdict| {
            matches!(verdict.outcome, Outcome::Pass | Outcome::Flaky)
                && check.failed.contains(&verdict.check)
        });
        if first_passed {
            return Ok(None);
        }
        let at_tip = self.known_failures_at(
            ctx,
            &tip,
            (&candidate.onto, &candidate.head),
            ticket,
            check.uncompared,
            &|name| {
                build_failed(check.replay, name)
                    || check.must_pass.iter().any(|held| held.contains(name))
            },
        );
        let all_known = check.uncompared.iter().all(|name| {
            at_tip.held.contains_key(name)
                || at_tip.settled.iter().any(|verdict| verdict.check == *name)
        });
        if !all_known {
            return Ok(None);
        }
        if at_tip.settled.is_empty() || !is_cloud(ctx) {
            steps::step(format!(
                "staging moved to {} where {} already fails; skipping comparison at {}",
                short(&tip),
                names(check.uncompared),
                short(&candidate.onto)
            ));
            return Ok(Some(Err(Checked::Moved(tip, Vec::new()))));
        }
        steps::step(format!(
            "reusing staging failure at {} for {} without comparing at {}",
            short(&tip),
            names(check.uncompared),
            short(&candidate.onto)
        ));
        Ok(Some(Ok(Compared {
            known: at_tip.held,
            verdicts: at_tip.settled,
            passed: Vec::new(),
        })))
    }

    #[allow(clippy::too_many_arguments)]
    fn run_on_staging(
        &self,
        ctx: &Context,
        holder: &str,
        candidate: &Rebased,
        onto: &Commit,
        recheck: &Recheck<'_>,
        left: &[CheckName],
        options: &RunOptions,
        turns: &mut Turns,
        settled: &mut dyn FnMut() -> bool,
    ) -> Result<super::super::comparison::RunOutcome, Result<Checked, Stop>> {
        let first = Recheck {
            source: recheck.source,
            repairs: &[],
            checks: left,
            left: &[],
            families: &[],
            tree_families: &[],
            sides: &Sides::default(),
            known: &[],
            held: &[],
            merged: None,
            gated_on: recheck.gated_on,
        };
        let empty = std::collections::HashSet::new();
        match self.verdicts_at_or_settled(
            ctx,
            holder,
            candidate,
            onto,
            &first,
            &empty,
            options,
            turns,
            Some(settled),
        ) {
            Ok(Ok(Some(ran))) => {
                turns.note_on_staging(ran.seconds);
                turns.kept.set(ran.tree);
                Ok(super::super::comparison::RunOutcome::Ran(ran.verdicts))
            }
            Ok(Ok(None)) => Ok(super::super::comparison::RunOutcome::Settled),
            Ok(Err(ended)) => Err(Ok(Checked::EndedEarly(ended))),
            Err(stop) => Err(Err(stop)),
        }
    }
}

/// The checks of `recheck` that an earlier pass found failing on `staging` and that still need an
/// answer from there.
///
/// A check that has since passed on a replay is left out while `staging` has changed none of its
/// inputs, because that pass answers it and what it does on `staging` decides nothing. Each later
/// pass used to compare it and report it to the hub again. In a cloud container the answer also
/// ended the landing's turn, so another landing could move the tip before the push each time.
fn unanswered(
    ctx: &Context,
    gate: &dyn LandGate,
    onto: &Commit,
    recheck: &Recheck<'_>,
    switch_on: &[CheckName],
    turns: &mut Turns,
) -> Vec<CheckName> {
    let mut checks: Vec<CheckName> = turns
        .fails_on_staging
        .iter()
        .map(|key| key.check.clone())
        .filter(|check| recheck.covers(check))
        // The landing has to pass these itself.
        .filter(|check| !recheck.repairs.contains(check) && !switch_on.contains(check))
        .collect();
    if !checks.is_empty() {
        let passed = turns.valid_verdicts(ctx, gate, onto);
        checks.retain(|check| !passed.contains_key(check));
    }
    checks
}

fn names(checks: &[CheckName]) -> String {
    let names: Vec<_> = checks.iter().map(CheckName::as_str).collect();
    names.join(", ")
}
