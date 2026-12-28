//! The activated abilities that some mana names by what they are rather than by their source:
//! equip abilities ([`AlsoPays::EquipAbilities`]), power-up abilities ([`AlsoPays::PowerUp`]), a
//! Class's levels ([`AlsoPays::ClassLevel`]) and the special actions taken from a hand ([`AlsoPays::SpecialActions`]).
//!
//! Implements: none. Names the ability a payment is for.
//! `remembered` compares it with the mana's restriction.

use vellum_card::{Ability, ActionSet, AlsoPays, Limit};

use crate::table::{Capability, GameTable};

/// Which of the abilities some mana names the ability being paid for is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Keyworded {
    /// None of them: any other ability.
    #[default]
    No,
    /// An equip ability ([`Ability::is_equip`]).
    Equip,
    /// A power-up ability ([`Limit::PowerUp`]).
    PowerUp,
    /// An ability indicated by a Class level bar ([`Ability::gains_class_level`]).
    ClassLevel,
    /// A special action taken from a hand, which is no activated ability (see CR 116.2), so mana for
    /// the abilities of some sources doesn't pay for it. Mana that names one of these actions does:
    /// foretelling, or none for plotting and suspending.
    SpecialAction(ActionSet),
}

impl Keyworded {
    /// Which one `ability` is.
    #[inline]
    pub(crate) fn of(ability: &Ability) -> Keyworded {
        if ability.is_equip() {
            Keyworded::Equip
        } else if ability.limit() == Limit::PowerUp {
            Keyworded::PowerUp
        } else if ability.gains_class_level() {
            Keyworded::ClassLevel
        } else if ability.is_special_action() {
            Keyworded::SpecialAction(if ability.is_foretell() {
                ActionSet::FORETELL
            } else {
                ActionSet::NONE
            })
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
            Keyworded::PowerUp => also == AlsoPays::PowerUp,
            Keyworded::ClassLevel => also == AlsoPays::ClassLevel,
            Keyworded::SpecialAction(action) => {
                matches!(also, AlsoPays::SpecialActions(set) if set.intersects(action))
            }
        }
    }
}

/// Whether `costs` pays a disturb cost on `spell` (see CR 702.146a) for mana restricted with
/// [`AlsoPays::Disturb`].
#[cold]
#[inline(never)]
pub(super) fn pays_disturb(
    also: AlsoPays,
    costs: vellum_card::Castings,
    spell: &vellum_card::Face,
    grants: &vellum_card::KeyedGrants,
) -> bool {
    also == AlsoPays::Disturb
        && costs
            .paid(spell, grants)
            .any(|o| matches!(o, vellum_card::CastingOption::Disturb(_)))
}
