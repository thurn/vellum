//! The activated abilities that some mana names by what they are rather than by their source:
//! equip abilities ([`AlsoPays::EquipAbilities`]) and a Class's levels ([`AlsoPays::ClassLevel`]).
//!
//! Implements: none. Names the ability a payment is for.
//! `remembered` compares it with the mana's restriction.

use vellum_card::{Ability, AlsoPays};

use crate::table::{Capability, GameTable};

/// Which of the abilities some mana names the ability being paid for is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Keyworded {
    /// None of them: any other ability.
    #[default]
    No,
    /// An equip ability ([`Ability::is_equip`]).
    Equip,
    /// An ability indicated by a Class level bar ([`Ability::gains_class_level`]).
    ClassLevel,
}

impl Keyworded {
    /// Which one `ability` is.
    #[inline]
    pub(crate) fn of(ability: &Ability) -> Keyworded {
        if ability.is_equip() {
            Keyworded::Equip
        } else if ability.gains_class_level() {
            Keyworded::ClassLevel
        } else {
            Keyworded::No
        }
    }

    /// [`Keyworded::of`], looked for only in a game whose cards make mana that remembers.
    #[inline]
    pub(crate) fn asked_of(t: &GameTable, ability: &Ability) -> Keyworded {
        if t.can(Capability::RemembersMana) {
            Keyworded::of(ability)
        } else {
            Keyworded::No
        }
    }

    /// Whether mana that `also` pays for this ability by naming it.
    pub(super) fn paid_by(self, also: AlsoPays) -> bool {
        match self {
            Keyworded::No => false,
            Keyworded::Equip => also == AlsoPays::EquipAbilities,
            Keyworded::ClassLevel => also == AlsoPays::ClassLevel,
        }
    }
}
