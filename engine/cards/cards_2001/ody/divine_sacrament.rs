// Generated from the card store by `just card header`: notes go below the end marker.
//! Divine Sacrament {1}{W}{W}
//! Enchantment
//!
//! White creatures get +1/+1.
//! Threshold — White creatures get an additional +1/+1 as long as there are seven or more cards in
//! your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THRESHOLD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

const WHITE_CREATURES: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Colors(Colors::WHITE),
]));

pub static CARD: CardDef = Printed::DivineSacrament
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: WHITE_CREATURES,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: WHITE_CREATURES,
            condition: Some(THRESHOLD),
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .card();
