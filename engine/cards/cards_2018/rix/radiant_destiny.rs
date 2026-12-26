// Generated from the card store by `just card header`: notes go below the end marker.
//! Radiant Destiny {2}{W}
//! Enchantment
//!
//! Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the
//! game.)
//! As this enchantment enters, choose a creature type.
//! Creatures you control of the chosen type get +1/+1. As long as you have the city's blessing,
//! they also have vigilance.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const CHOSEN_CREATURES: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Chosen(ChosenKind::CreatureType),
]);

pub static CARD: CardDef = Printed::RadiantDestiny
    .keywords(Keywords::ASCEND)
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(CHOSEN_CREATURES),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(CHOSEN_CREATURES),
            condition: Some(Condition::Holds(
                you(),
                vellum_card::PlayerDesignation::CitysBlessing,
            )),
            modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
        }),
    ])
    .card();
