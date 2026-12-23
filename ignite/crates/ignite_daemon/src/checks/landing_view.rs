//! Which checks a landing's gate leaves out as known to fail, given the checks the landing found
//! failing at its base (see `crate::land::base`).

use ignite_core::ids::{CheckName, TicketId};

use super::gate::Excused;
use super::plan;

/// Gives each check in `excused` its regression ticket, so the plan leaves it out as known to
/// fail. The view already names the ticket being landed (see [`plan::GateView::new`]).
///
/// A check that `excused` names under the landing ticket itself is taken out of the view and
/// returned, to be listed as known to fail. There are two kinds:
///
/// - A check that also fails at a base older than the tip, which the landing runs on the replayed
///   commit instead (see `crate::land::older_base`). It is left out whatever the change edits,
///   and whether or not another ticket holds its regression, because the replay judges it.
/// - A check of the landing ticket's own regressions, which the change is meant to fix, so the
///   plan runs it until the landing finds it failing at its base as well (see
///   `crate::land::base`). It still runs when the change edits its own file. A ticket that held
///   checks of several landings could once land its fix for one only after every other passed.
///
/// The first kind must not stay in the view under the landing ticket: the plan takes such a
/// check for one the landing fixes and runs it. Until 2026-12-23 it did, so the gate ran every
/// check it had left to the replay, and the landing threw the whole pass away.
pub(super) fn landing_view(
    view: &mut plan::GateView,
    excused: &Excused,
) -> Vec<(CheckName, TicketId)> {
    let landing = view.landing.clone();
    let mut fails_at_base = Vec::new();
    view.checks.retain_mut(|check| {
        let Some(ticket) = excused.get(&check.check) else {
            return true;
        };
        if landing.as_ref() == Some(ticket) {
            let own = check.regression == landing;
            if own && check.edited {
                return true;
            }
            fails_at_base.push((check.check.clone(), ticket.clone()));
            return false;
        }
        check.regression.get_or_insert_with(|| ticket.clone());
        true
    });
    fails_at_base
}
