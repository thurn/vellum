//! The static abilities that leave a planeswalker one loyalty counter when damage would remove all
//! of them ([`Rewrite::LeaveOneLoyalty`]).
//!
//! The damage itself is not changed or prevented, so lifelink and the abilities that trigger on
//! damage see all of it. Each source of combat damage removes its counters in turn, and each one that
//! would remove the last leaves it, so several sources dealing damage at once leave one counter as
//! well.
//!
//! Implements: none. The damage module declares the results of damage (see CR 120.3c).

use vellum_card::{Replaced, Replacement, Rewrite};
use vellum_kernel::Number as _;
use vellum_kernel::chosen::ChosenValue;

use crate::card::{Ability, AbilityKind};
use crate::filter::Evaluate as _;
use crate::layout::Layout;
use crate::replacement::event::ReplacementKind;
use crate::state::{CounterKind, State};
use crate::table::GameTable;

/// Whether `amount` damage dealt to the permanent in `slot` would remove all of its loyalty
/// counters and an ability in force leaves one of them instead. The ability's filter is read for its
/// permanent's controller, with the value that permanent chose as it entered. Out of line: only a
/// game with such a card asks.
#[cold]
#[inline(never)]
pub(super) fn is_left<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    amount: L::Count,
) -> bool {
    let loyalty = s.counters_of(slot, CounterKind::Loyalty);
    if loyalty.is_zero() || amount < loyalty {
        return false;
    }
    let leaves_one = |_, a: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces: Replaced::AllLoyaltyFromDamage(filter),
            rewrite: Rewrite::LeaveOneLoyalty,
        } if a.kind() == AbilityKind::Replacement => Some(filter),
        _ => None,
    };
    crate::replacement::replacements(s, t, ReplacementKind::Damage, leaves_one).any(
        |(by, _, ability, filter)| {
            let chosen = s.chosen(by).map_or(0, ChosenValue::x);
            let you = s.controller(by);
            let applies = filter.matches_x(s, t, slot, you, &s.words_of(by), chosen);
            if applies {
                crate::coverage::hit(ability);
            }
            applies
        },
    )
}
