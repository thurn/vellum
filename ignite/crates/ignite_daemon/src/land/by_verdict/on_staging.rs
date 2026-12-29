//! The checks that a pass of a landing by verdict runs on the `staging` commit before its replay,
//! because an earlier pass found them failing there and lost the tip before it could file them.

use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::Outcome;

use super::super::base::verify_superseded;
use super::super::both_sides::Sides;
use super::super::comparison::Question;
use super::super::env::{CheckVerdict, LandGate};
use super::super::evidence::Passes;
use super::recheck::{
    Checked, Recheck, ReplayRegressions, already_fails, build_failed, does_not_compile,
    file_regressions,
};
use super::turn::Turns;
use super::{Landing, Rebased, Stop, short};
use crate::checks::{Excused, RunOptions};
use crate::server::Context;
use crate::steps;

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
        let checks = unanswered(ctx, self.gate.as_ref(), onto, recheck, switch_on, turns);
        if checks.is_empty() {
            return Ok(Ok(OnStaging::default()));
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
        let ticket = options.ticket.as_ref();
        let question = Question {
            onto,
            ticket,
            checks: &checks,
            refuses_regression: &|_| true,
            waits,
            passes: Passes::Ignored,
            retry: None,
        };
        let compared = self.compare_once(ctx, &question, run);
        let verdicts = match compared {
            Ok(compared) => compared.verdicts,
            Err(Ok(over)) => return Ok(Err(over)),
            Err(Err(stop)) => return Err(stop),
        };
        let failing: Vec<_> = verdicts
            .iter()
            .filter(|verdict| verdict.outcome == Outcome::Fail)
            .collect();
        let regressions = if failing.is_empty() {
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
                        None => return Ok(Err(Checked::Moved(tip))),
                    }
                }
            }
        };
        if !regressions.unfiled.is_empty() {
            turns.end();
        }
        let mut known = Vec::new();
        let mut lines = Vec::new();
        for check in checks {
            let filed = regressions.excused.get(&check);
            if let Some(ticket) = filed.filter(|ticket| options.ticket.as_ref() != Some(*ticket)) {
                lines.push(already_fails(&check, ticket));
            } else if build_failed(&verdicts, &check) {
                lines.push(does_not_compile(&check, onto));
            } else {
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
            Ok(Err(why)) => Err(Ok(Checked::EndedEarly(why))),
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
