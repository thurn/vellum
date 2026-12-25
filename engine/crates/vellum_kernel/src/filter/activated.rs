//! Whether an object has an activated ability
//! ([`Filter::HasActivatedAbility`](vellum_card::Filter::HasActivatedAbility)).
//!
//! Implements: none. Tells the abilities of an object apart by their kind (see CR 602.1).

use vellum_card::{Ability, AbilityKind, Face, Words};

use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// Whether `a` is an activated ability, a mana ability or not. A special action has the shape of
/// one and is none (see [CR 116.1]): "Special actions are actions a player may take when they
/// have priority that don't use the stack."
///
/// [CR 116.1]: https://yawgatog.com/resources/magic-rules/#R1161
fn is_activated(a: &Ability) -> bool {
    matches!(a.kind(), AbilityKind::Activated | AbilityKind::Mana) && !a.is_special_action()
}

/// Whether `face` prints an activated ability, or has the mana ability of a basic land type (see
/// CR 305.6).
pub fn prints_one(face: &Face) -> bool {
    face.abilities.iter().any(is_activated) || crate::table::land_mana(face, &Words::NONE) != 0
}

impl<L: Layout> State<L> {
    /// Whether the object in `slot` has an activated ability now: a permanent after the layers,
    /// and a card elsewhere with what effects give it there.
    #[cold]
    #[inline(never)]
    pub(crate) fn has_activated_ability(&self, t: &GameTable, slot: L::Slot) -> bool {
        self.has_activated_ability_so_far(t, slot) || self.intrinsic_mana(t, slot) != 0
    }

    /// [`State::has_activated_ability`] of a card or spell whose characteristics are being worked
    /// out zone by zone: without the mana abilities that its land types would give it.
    #[cold]
    #[inline(never)]
    pub(super) fn has_activated_ability_so_far(&self, t: &GameTable, slot: L::Slot) -> bool {
        self.abilities(t, slot).any(|(_, a)| is_activated(a)) || self.card_grant(slot, 0).is_some()
    }
}
