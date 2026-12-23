//! Checks that fail in a landing by verdict's gate and at its base as well, when that base is
//! older than the tip: they are left out of the gate and run on the replayed commit.

use std::collections::BTreeSet;

use ignite_core::ids::{CheckName, Commit, TicketId};
use ignite_core::protocol::hub::FixSource;

use super::base::Pass;
use super::{Landing, short};
use crate::checks::{Excused, GateRun};
use crate::server::Context;
use crate::steps;

impl Landing {
    /// Whether every check in `failed` is a regression the hub records as fixed between the
    /// landing's older base and the staging tip: its first bad commit is the base or an
    /// ancestor of it, and the commit that fixed it is not in the base but is in the tip. The
    /// failures then fail at the base too, and the tip holds their fixes, so comparing them at
    /// the base would only confirm what the landing does next anyway: run them on the replay,
    /// where a check that still fails is compared and filed as usual. `false` when the base is
    /// the tip, when any check lacks such a fix or holds one of the landing ticket's own
    /// regressions, or when the commits cannot be read.
    ///
    /// In the week to 2026-12-10, comparisons at an older base built the client in a landing
    /// tree for about 28 core-hours, and at least 6 of them only rediscovered regressions that
    /// a landed fix had already closed.
    pub(super) fn fixed_since_base(
        &self,
        ctx: &Context,
        pass: &Pass<'_>,
        failed: &[CheckName],
    ) -> bool {
        if pass.onto_tip || failed.is_empty() || failed.iter().any(|c| pass.own.contains(c)) {
            return false;
        }
        let base = &pass.rebased.onto;
        let Ok(tip) = ctx.git.tip(&ctx.config.repository.staging) else {
            return false;
        };
        if tip == *base {
            return false;
        }
        let ancestor = |a: &Commit, b: &Commit| ctx.git.is_ancestor(a, b).unwrap_or(false);
        let fixed = |check: &CheckName| {
            self.gate.fixes(check).iter().any(|fix| {
                let (Some(first_bad), Some(fixing)) = (&fix.first_bad, &fix.fixing_commit) else {
                    return false;
                };
                fix.source == FixSource::Regression
                    && ancestor(first_bad, base)
                    && !ancestor(fixing, base)
                    && ancestor(fixing, &tip)
            })
        };
        failed.iter().all(fixed)
    }

    /// Leaves `failed`, which fail at the landing's older base as well, out of the gate, by
    /// adding them to `excused` under the landing ticket. The landing runs them on the replayed
    /// commit before it pushes, which judges the change together with whatever fixed them (see
    /// [`left_to_replay`]). `false` when the landing has no ticket.
    ///
    /// The landing used to rebase onto the tip instead and run its whole gate there, which
    /// built again every output that the commits landed since could change. In the two hours to
    /// 5:50 AM Pacific on 2026-12-23, that ended the first pass of five cloud landings, three of
    /// them for one failing test that needs no build. One then spent 7 minutes on builds alone.
    pub(super) fn leave_to_replay(
        pass: &Pass<'_>,
        failed: &[CheckName],
        excused: &mut Excused,
    ) -> bool {
        let Some(ticket) = &pass.options.ticket else {
            return false;
        };
        steps::step(format!(
            "leaving {} to the replay: failing at the base {} too",
            failed
                .iter()
                .map(CheckName::as_str)
                .collect::<Vec<_>>()
                .join(", "),
            short(&pass.rebased.onto)
        ));
        excused.extend(failed.iter().map(|check| (check.clone(), ticket.clone())));
        true
    }
}

/// The checks a gate on a base older than the tip left out because they fail there too, which
/// the landing runs on the replayed commit instead: those that `excused` lists under the landing
/// ticket (see [`Landing::leave_to_replay`]) and that ticket does not hold as its own
/// regressions (`own`). A check excused under another ticket has its regression filed at the tip.
pub(super) fn left_to_replay(
    excused: &Excused,
    landing: Option<&TicketId>,
    own: &BTreeSet<CheckName>,
) -> Vec<CheckName> {
    excused
        .iter()
        .filter(|(check, ticket)| landing == Some(*ticket) && !own.contains(*check))
        .map(|(check, _)| check.clone())
        .collect()
}

/// Marks `gated`, a gate whose failures cannot be compared, when only a gate on the tip can say
/// whether the change is at fault: its base is older than the tip, and either it hit incomplete
/// checks, or a check of [`left_to_replay`] failed all the same. A gate runs a check whose own
/// file the change edits even when it is left out.
pub(super) fn note_older_base(pass: &Pass<'_>, gated: &mut GateRun, excused: &Excused) {
    let left = left_to_replay(excused, pass.options.ticket.as_ref(), pass.own);
    if (pass.onto_tip && left.is_empty()) || steps::stop_requested() {
        return;
    }
    let failed: Vec<String> = gated
        .confirmed_failures()
        .unwrap_or_default()
        .iter()
        .filter(|check| left.contains(check))
        .map(ToString::to_string)
        .collect();
    if failed.is_empty() {
        gated.fails_at_older_base |= gated.has_incomplete();
        return;
    }
    gated.fails_at_older_base = true;
    gated.base = Some(format!(
        "{} fails at the base {} as well, and runs in the gate because the change edits it",
        failed.join(", "),
        short(&pass.rebased.onto)
    ));
}
