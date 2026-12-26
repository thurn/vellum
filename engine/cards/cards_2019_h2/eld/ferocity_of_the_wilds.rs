// Generated from the card store by `just card header`: notes go below the end marker.
//! Ferocity of the Wilds {2}{R}
//! Enchantment
//!
//! Attacking non-Human creatures you control get +1/+0 and have trample.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FerocityOfTheWilds
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Subtype(Subtype::Human)),
            Filter::Whose(&Players::You),
            Filter::Attacking,
        ])),
        condition: None,
        modifications: &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
