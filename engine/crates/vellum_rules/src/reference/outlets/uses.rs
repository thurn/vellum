//! How often a mana ability without {T} may still be activated, as the brute force counts it.
//!
//! Implements: none. Reads counters and activation limits for the reference in the parent module.

use vellum_card::CounterKind;

use crate::card::{Ability, ObjectAbility};
use crate::layout::Layout;
use crate::state::State;

/// What one of the search's counts says is left of a permanent: counters its mana abilities
/// remove, or the activation a limit allows ("Activate only once each turn.", see CR 602.5b).
#[derive(Clone, Copy)]
pub(super) enum Uses {
    Counters(CounterKind),
    Limit(ObjectAbility, &'static Ability),
}

impl Uses {
    /// How many activations are left to the permanent in `slot`.
    pub(super) fn left<L: Layout>(self, s: &State<L>, slot: L::Slot) -> u64 {
        match self {
            Uses::Counters(kind) => {
                vellum_kernel::UnsignedNumber::to_u64(s.counters_of(slot, kind))
            }
            Uses::Limit(ability, a) => {
                u64::from(!super::super::sequences::used_up(s, slot, ability, a))
            }
        }
    }
}
