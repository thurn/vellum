//! Which mana abilities with an activation limit the brute force may still activate.
//!
//! Implements: none. Reads activation limits for the reference in the parent module.

use crate::card::{Ability, Limit, ObjectAbility};
use crate::continuous::rule_change;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::{GameTable, put_counter, removed_counter};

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
        Limit::EachTurnUpToAmount => unreachable!("no mana ability is limited by an amount"),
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

/// How many activations a counter-removing ([`removed_counter`]) or counter-putting
/// ([`put_counter`]) mana ability of `slot` allows now, or `None` for any other ability.
pub(super) fn counter_activations<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
    limited: bool,
) -> Option<u64> {
    if let Some((kind, each)) = removed_counter(a) {
        let has = vellum_kernel::UnsignedNumber::to_u64(s.counters_of(slot, kind));
        let mut n = has / u64::from(each);
        if limited {
            n = n.min(left(s, t, slot, ability, a).into());
        }
        return Some(n);
    }
    if let Some((kind, _)) = put_counter(a) {
        if rule_change::permanent_cant_get_counters(s, t, slot, kind) {
            return Some(0);
        }
        return Some(if limited {
            left(s, t, slot, ability, a).into()
        } else {
            1
        });
    }
    None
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
