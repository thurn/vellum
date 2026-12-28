//! Which mana abilities with an activation limit the brute force may still activate.
//!
//! Implements: none. Reads activation limits for the reference in the parent module.

use crate::card::{Ability, Limit, ObjectAbility};
use crate::continuous::rule_change;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// Whether `a`, the ability `ability` of the permanent in `slot`, has an activation limit and was
/// activated already, so no payment can activate it again (see CR 702.177a): "Activate only
/// once.", or not again this turn (see CR 602.5b). Read from the memo itself, apart from the
/// solver's own check of the limit. An exhaust ability that an effect lets its controller
/// activate again (see CR 702.177b) isn't used up.
pub(super) fn used_up<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
) -> bool {
    match s.activation_limit(t, ability, a) {
        Limit::None => false,
        Limit::Exhaust => {
            s.used_once(t, slot, ability) && !rule_change::exhausts_again(s, t, s.controller(slot))
        }
        Limit::Once => s.used_once(t, slot, ability),
        Limit::PowerUp => !rule_change::power_up_open(s, t, s.controller(slot), slot, ability),
        Limit::OnceEachTurn | Limit::Boast | Limit::FirstTimeEachTurn | Limit::DoOnceEachTurn => {
            s.used_this_turn(t, slot, ability)
        }
        Limit::TwiceEachTurn => s.uses_this_turn(t, slot, ability) >= 2,
        Limit::ThriceEachTurn => s.uses_this_turn(t, slot, ability) >= 3,
    }
}

/// How many activations the limit of `ability`, one that has not reached it ([`used_up`]), leaves
/// this turn: three at most for "no more than three times each turn", and one for every other
/// limit.
pub(super) fn left<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
) -> u8 {
    if s.activation_limit(t, ability, a) == Limit::ThriceEachTurn {
        let used = s.uses_this_turn(t, slot, ability);
        3 - u8::try_from(used.min(3)).expect("at most three")
    } else {
        1
    }
}

/// Whether `player` has an exhaust mana ability they may activate only again, under an effect
/// that allows it for one exhaust ability before any other (see CR 702.177b). The brute force
/// has no such order, and gives up where one is.
pub(super) fn reuses<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    s.battlefield().iter().any(|&slot| {
        s.controller(slot) == player
            && s.abilities(t, slot).any(|(ability, a)| {
                a.kind() == crate::card::AbilityKind::Mana
                    && a.limit() == Limit::Exhaust
                    && s.used_once(t, slot, ability)
                    && !used_up(s, t, slot, ability, a)
            })
    })
}
