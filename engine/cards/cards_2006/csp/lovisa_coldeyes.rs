// Generated from the card store by `just card header`: notes go below the end marker.
//! Lovisa Coldeyes {3}{R}{R}
//! Legendary Creature — Human, 3/3
//!
//! Each creature that's a Barbarian, a Warrior, or a Berserker gets +2/+2 and has haste.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LovisaColdeyes
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Barbarian),
                Filter::Subtype(Subtype::Warrior),
                Filter::Subtype(Subtype::Berserker),
            ]),
        ])),
        condition: None,
        modifications: &[
            Modification::ModifyPt(2, 2),
            Modification::AddKeywords(Keywords::HASTE),
        ],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
