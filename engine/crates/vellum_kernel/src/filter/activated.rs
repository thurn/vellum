//! Whether an object has a mana ability
//! ([`Filter::HasManaAbility`](vellum_card::Filter::HasManaAbility)), an activated ability
//! ([`Filter::HasActivatedAbility`](vellum_card::Filter::HasActivatedAbility)), one that is no
//! mana ability
//! ([`Filter::HasNonManaActivatedAbility`](vellum_card::Filter::HasNonManaActivatedAbility)), or
//! more than one
//! ([`Condition::HasAnotherActivatedAbility`](vellum_card::Condition::HasAnotherActivatedAbility)).
//!
//! Implements: none. Tells the abilities of an object apart by their kind (see CR 602.1).

use vellum_card::{Ability, AbilityKind, Face, ManaChange, Words};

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

/// Whether `a` is an activated ability and no mana ability (see CR 605.1a), nor a special action.
fn is_activated_beyond_mana(a: &Ability) -> bool {
    a.kind() == AbilityKind::Activated && !a.is_special_action()
}

/// Whether `a` is a mana ability: an activated one (see CR 605.1a) or a triggered one (see
/// CR 605.1b). A replacement effect that changes the mana a permanent produces is neither (see
/// CR 106.12b).
fn is_mana(a: &Ability) -> bool {
    a.kind() == AbilityKind::Mana || matches!(a.changes_mana(), Some(ManaChange::Adds { .. }))
}

/// Whether `face` prints a mana ability, or has that of a basic land type (see CR 305.6).
pub fn prints_mana(face: &Face) -> bool {
    face.abilities.iter().any(is_mana) || crate::table::land_mana(face, &Words::NONE) != 0
}

/// Whether `face` prints an activated ability that isn't a mana ability.
pub fn prints_one_beyond_mana(face: &Face) -> bool {
    face.abilities.iter().any(is_activated_beyond_mana)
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
        self.abilities(t, slot).any(|(_, a)| is_activated(a))
            || self.given_activations(t, slot).next().is_some()
    }

    /// The activated abilities among those effects give the card in `slot`. A card in exile may
    /// have been given a triggered one ([`vellum_card::KeywordEffect::GainInExile`]).
    fn given_activations<'s>(
        &'s self,
        t: &'s GameTable,
        slot: L::Slot,
    ) -> impl Iterator<Item = &'static Ability> + 's {
        (self.card_grants(t, slot))
            .map(|given| given.ability(t))
            .filter(|a| is_activated(a))
    }

    /// Whether the object in `slot` has an activated ability now that isn't a mana ability: a
    /// permanent after the layers, and a card elsewhere with what effects give it there, which is
    /// never a mana ability.
    #[cold]
    #[inline(never)]
    pub(super) fn has_non_mana_activated_ability(&self, t: &GameTable, slot: L::Slot) -> bool {
        self.abilities(t, slot)
            .any(|(_, a)| is_activated_beyond_mana(a))
            || self.given_activations(t, slot).next().is_some()
    }

    /// Whether the object in `slot` has a mana ability now: a permanent after the layers. What
    /// effects give a card elsewhere is never a mana ability.
    #[cold]
    #[inline(never)]
    pub(super) fn has_mana_ability(&self, t: &GameTable, slot: L::Slot) -> bool {
        self.has_mana_ability_so_far(t, slot) || self.intrinsic_mana(t, slot) != 0
    }

    /// [`State::has_mana_ability`] of a card or spell whose characteristics are being worked out
    /// zone by zone: without the mana abilities that its land types would give it.
    #[cold]
    #[inline(never)]
    pub(super) fn has_mana_ability_so_far(&self, t: &GameTable, slot: L::Slot) -> bool {
        self.abilities(t, slot).any(|(_, a)| is_mana(a))
    }

    /// Whether the object in `slot` has two or more activated abilities now, so that each has
    /// another beside it: its own and those effects gave it, mana abilities and those of its
    /// basic land types among them (see CR 305.6).
    #[cold]
    #[inline(never)]
    pub fn has_several_activated_abilities(&self, t: &GameTable, slot: L::Slot) -> bool {
        let intrinsic = self.intrinsic_mana(t, slot).count_ones() as usize;
        let given = self.given_activations(t, slot).take(2).count();
        let written = self.abilities(t, slot).filter(|(_, a)| is_activated(a));
        intrinsic + given + written.take(2).count() >= 2
    }
}
