// Generated from the card store by `just card header`: notes go below the end marker.
//! Archon of the Wild Rose {2}{W}{W}
//! Creature — Archon, 4/4
//!
//! Flying
//! Other creatures you control that are enchanted by Auras you control have base power and
//! toughness 4/4 and have flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchonOfTheWildRose
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Enchanted { ours: true },
        ]))),
        condition: None,
        modifications: &[
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
            Modification::AddKeywords(Keywords::FLYING),
        ],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
