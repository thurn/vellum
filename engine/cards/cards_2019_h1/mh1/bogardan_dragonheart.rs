// Generated from the card store by `just card header`: notes go below the end marker.
//! Bogardan Dragonheart {2}{R}
//! Creature — Human Shaman, 2/2
//!
//! Sacrifice another creature: Until end of turn, this creature becomes a Dragon with base power
//! and toughness 4/4, flying, and haste.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BogardanDragonheart
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_another(
            Filter::Types(Types::CREATURE),
        )]))
        .effect(&modify(
            this(),
            &[
                Modification::SetSubtype(Subtype::Dragon),
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                Modification::AddKeywords(Keywords::FLYING.union(Keywords::HASTE)),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
