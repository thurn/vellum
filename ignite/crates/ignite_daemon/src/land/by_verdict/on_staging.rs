//! The checks that a pass of a landing by verdict runs on the `staging` commit before its replay,
//! because an earlier pass found them failing there and lost the tip before it could file them.

use ignite_core::ids::CheckName;
use ignite_core::protocol::Outcome;

use super::super::both_sides::Sides;
use super::super::env::CheckVerdict;
use super::recheck::{
    Checked, Recheck, ReplayRegressions, already_fails, build_failed, does_not_compile,
    file_regressions,
};
use super::turn::Turns;
use super::{Landing, Rebased, Stop, short};
use crate::checks::RunOptions;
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
        let checks: Vec<CheckName> = turns
            .fails_on_staging
            .iter()
            .map(|key| key.check.clone())
            .filter(|check| recheck.checks.contains(check))
            // The landing has to pass these itself.
            .filter(|check| !recheck.repairs.contains(check) && !switch_on.contains(check))
            .collect();
        if checks.is_empty() {
            return Ok(Ok(OnStaging::default()));
        }
        let onto = &candidate.onto;
        steps::step(format!(
            "running {} at staging {} first, where an earlier pass found them failing",
            names(&checks),
            short(onto)
        ));
        let first = Recheck {
            repairs: &[],
            checks: &checks,
            families: &[],
            sides: &Sides::default(),
            known: &[],
        };
        let verdicts =
            match self.verdicts_at(ctx, holder, candidate, onto, &first, options, turns)? {
                Ok((verdicts, seconds, tree)) => {
                    turns.note_on_staging(seconds);
                    turns.kept = Some(tree);
                    verdicts
                }
                Err(why) => return Ok(Err(Checked::TurnOver(why))),
            };
        let failing: Vec<_> = verdicts
            .iter()
            .filter(|verdict| verdict.outcome == Outcome::Fail)
            .collect();
        let regressions = if failing.is_empty() {
            ReplayRegressions::default()
        } else {
            match file_regressions(ctx, onto, &failing, turns.fails_on_staging.iter())? {
                Ok(filed) => filed,
                Err(tip) => return Ok(Err(Checked::Moved(tip))),
            }
        };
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
}

fn names(checks: &[CheckName]) -> String {
    let names: Vec<_> = checks.iter().map(CheckName::as_str).collect();
    names.join(", ")
}
