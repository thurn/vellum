//! How often a mana ability without {T} may still be activated, as the brute force counts it.
//!
//! Implements: none. Reads counters and activation limits for the reference in the parent module.

use vellum_card::CounterKind;

use crate::card::{Ability, AbilityKind, CostPart, ObjectAbility};
use crate::layout::Layout;
use crate::state::State;
use crate::table::{GameTable, reveal_mana, tap_x_mana};

/// What one of the search's counts says is left of a permanent: counters its mana abilities
/// remove, or the activations a limit allows ("Activate only once each turn.", see CR 602.5b).
#[derive(Clone, Copy)]
pub(super) enum Uses {
    Counters(CounterKind),
    Limit(ObjectAbility, &'static Ability),
}

impl Uses {
    /// How many activations are left to the permanent in `slot`.
    pub(super) fn left<L: Layout>(self, s: &State<L>, t: &GameTable, slot: L::Slot) -> u64 {
        match self {
            Uses::Counters(kind) => {
                vellum_kernel::UnsignedNumber::to_u64(s.counters_of(slot, kind))
            }
            Uses::Limit(ability, a) => {
                if crate::reference::limits::used_up(s, t, slot, ability, a) {
                    0
                } else {
                    crate::reference::limits::left(s, t, slot, ability, a).into()
                }
            }
        }
    }
}

/// Whether `a` is a mana ability whose cost takes chosen objects to pay it, or whose controller
/// chooses who gets its mana, which may be the payer: read off its cost and its instructions, as the engine's own test of an outlet is not used here. Reveal-mana abilities
/// (`reveal_mana`) are planned by the payment solver, not treated as outlets, and no payment activates
/// one that taps X permanents (`tap_x_mana`).
pub(in crate::reference) fn is_outlet(a: &Ability) -> bool {
    a.kind() == AbilityKind::Mana
        && reveal_mana(a).is_none()
        && tap_x_mana(a).is_none()
        && (a.is_for_chosen_player()
            || (a.cost().parts().iter()).any(|part| matches!(part, CostPart::Chosen(..))))
}
