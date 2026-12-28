//! What a landing by verdict does about failures that come from a base older than the tip.
//! Checks that fail in its gate and at that base as well are left out of the gate and run on
//! the replayed commit. A base on which a product did not build is replaced by the tip before
//! the ticket's next gate.

use std::collections::BTreeSet;
use std::sync::PoisonError;

use ignite_core::ids::{CheckName, Commit, TicketId};
use ignite_core::protocol::hub::{FixSource, IncompleteReason};
use ignite_store::local::land_broken_bases;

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
    /// [`left_to_replay`]). That holds for a check whose own file the change edits as well: the
    /// replay holds the edit. `false` when the landing has no ticket.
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
        Self::leave_as(pass, failed, excused, "failing at the base too")
    }

    /// Leaves the incomplete checks of `gated` to the replay as well, so that the rest of the
    /// gate counts, when that gate is on a base older than the tip. A check that could not run
    /// on the old base may run on the tip, and one that is incomplete on the replay too refuses
    /// the landing. `false` when only a whole gate on the tip can judge the change: a family
    /// could not be listed, a build failed, or the check is one of the ticket's own regressions,
    /// which the gate itself must see pass.
    ///
    /// In the six hours to 10:35 AM Pacific on 2026-12-24, 17 passes of cloud landings ended
    /// with an incomplete gate at an older base, and the landings ran their whole gate again.
    /// The lost passes had taken 194 minutes.
    pub(super) fn leave_incomplete(
        pass: &Pass<'_>,
        gated: &GateRun,
        excused: &mut Excused,
    ) -> bool {
        if !pass.replays || pass.repair.is_some() || !on_older_base(pass, excused) {
            return false;
        }
        let Some(checks) = gated.incomplete_checks() else {
            return false;
        };
        let judged_here = |c: &CheckName| excused.contains_key(c) || pass.own.contains(c);
        !checks.iter().any(judged_here)
            && Self::leave_as(pass, &checks, excused, "incomplete at the base")
    }

    /// Leaves `checks` to the replay, and says `why` in the landing's steps.
    fn leave_as(pass: &Pass<'_>, checks: &[CheckName], excused: &mut Excused, why: &str) -> bool {
        let Some(ticket) = &pass.options.ticket else {
            return false;
        };
        steps::step(format!(
            "leaving {} to the replay: {why} ({})",
            checks
                .iter()
                .map(CheckName::as_str)
                .collect::<Vec<_>>()
                .join(", "),
            short(&pass.rebased.onto)
        ));
        excused.extend(checks.iter().map(|check| (check.clone(), ticket.clone())));
        true
    }
}

impl Landing {
    /// Remembers `base` when `gated`, the gate of `ticket` on it, could not build a product,
    /// and forgets the ticket's base when everything it asked for built.
    pub(super) fn note_broken_base(&self, ticket: &TicketId, base: &Commit, gated: &GateRun) {
        let Some(db) = &self.emergency_db else { return };
        let run = &gated.run;
        let broken = !run.build_failures.is_empty()
            || !run.listing_build_failures.is_empty()
            || (run.failures.iter()).any(|f| f.reason == Some(IncompleteReason::BuildFailed));
        let conn = db.lock().unwrap_or_else(PoisonError::into_inner);
        let written = if broken {
            land_broken_bases::record(&conn, ticket.as_str(), base.as_str())
        } else {
            land_broken_bases::forget(&conn, ticket.as_str())
        };
        if let Err(error) = written {
            eprintln!("ignite: the base {ticket} could not build on was not kept: {error}");
        }
    }

    /// Whether the last gate of `ticket` could not build a product on `base` and `tip` is
    /// another commit, so that the landing moves to `tip` before it rechecks or builds
    /// anything. The repair may be on the tip, and building the old base again would only fail
    /// again. A break of the change's own fails there too and refuses the landing as before.
    ///
    /// On 2026-12-28 at about 6:09 AM Pacific, a cloud landing spent 118 seconds building two
    /// broken products on the base that the landing before it had left the tree on, and only
    /// then moved to the newer tip.
    pub(super) fn base_is_broken(&self, ticket: &TicketId, base: &Commit, tip: &Commit) -> bool {
        let Some(db) = &self.emergency_db else {
            return false;
        };
        let conn = db.lock().unwrap_or_else(PoisonError::into_inner);
        let known = land_broken_bases::get(&conn, ticket.as_str()).unwrap_or_else(|error| {
            eprintln!("ignite: the base {ticket} could not build on was not read: {error}");
            None
        });
        base != tip && known.as_deref() == Some(base.as_str())
    }
}

/// Whether the gate of `pass` judges the change on a base that is not the tip: the base is
/// older, or it left checks to the replay because the tip moved. A stopped landing asks nothing.
pub(super) fn on_older_base(pass: &Pass<'_>, excused: &Excused) -> bool {
    let left = left_to_replay(excused, pass.options.ticket.as_ref(), pass.own);
    (!pass.onto_tip || !left.is_empty()) && !steps::stop_requested()
}

/// The checks a gate on a base older than the tip left out because they fail or are incomplete
/// there, which the landing runs on the replayed commit instead: those that `excused` lists under the landing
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
/// whether the change is at fault: it is incomplete in a way that [`Landing::leave_incomplete`]
/// cannot leave to the replay, on a base older than the tip.
pub(super) fn note_older_base(pass: &Pass<'_>, gated: &mut GateRun, excused: &Excused) {
    if on_older_base(pass, excused) {
        gated.fails_at_older_base |= gated.has_incomplete();
    }
}
