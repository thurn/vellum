//! The abilities of permanents that prevent damage and then do something for each 1 damage
//! "prevented this way" ([`Follows`]): gain life, put counters on what would have been dealt the
//! damage, or create tokens.
//!
//! Implements: none. Reads the rewrites that its parent module gathers.

use super::super::{Candidate, Change, Follows, shield_follows};
use crate::card::Rewrite;
use crate::ids::Seat;

/// What `rewrite` does to damage that can be prevented, if it is one of these. Damage that can't
/// be is dealt with nothing to follow, since none of it was "prevented this way" (see CR 615.12).
pub(super) fn change(rewrite: Rewrite) -> Option<Change> {
    let follows = if rewrite == Rewrite::PreventAndGainLife {
        Follows::GainLife
    } else if let Rewrite::PreventAndAddCountersToDamaged(kind) = rewrite {
        Follows::Counters(kind)
    } else if let Rewrite::PreventAndCreateTokens(token) = rewrite {
        Follows::Tokens(token)
    } else {
        return None;
    };
    Some(Change::PreventAndThen(follows))
}

/// The first effect of `found` that prevents the damage and gives the affected player something for
/// it, and the first other that does something else, as the one applied leaves the other no damage:
/// an ability of the permanent dealt the damage that puts counters on it or triggers, or one of
/// another permanent that gains life or puts counters, or a shield that does so for `affected`, that
/// player. Several alike do the same, whichever is
/// applied.
pub(super) fn wanted<S: Copy>(
    found: &(impl Iterator<Item = Candidate<S>> + Clone),
    affected: Seat,
) -> [Option<Candidate<S>>; 2] {
    let mut wanted = (found.clone()).filter(|c| {
        matches!(
            c.change,
            Change::PreventForCounters { .. }
                | Change::PreventForTrigger { .. }
                | Change::PreventAndThen(Follows::GainLife | Follows::Counters(_))
        ) || shield_follows::gives(c.change, affected)
    });
    let first = wanted.next();
    let other = first.and_then(|first| wanted.find(|c| c.change != first.change));
    [first, other]
}

/// Whether `change` prevents the damage and gives another player than `affected` tokens or life for
/// it, which that player would rather spare them.
pub(super) fn gives_another(change: Change, affected: Seat) -> bool {
    matches!(change, Change::PreventAndThen(Follows::Tokens(_)))
        || shield_follows::gives_another(change, affected)
}
