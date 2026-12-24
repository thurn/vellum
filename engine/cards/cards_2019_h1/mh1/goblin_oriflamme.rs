// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Oriflamme {1}{R}
//! Enchantment
//!
//! Attacking creatures you control get +1/+0.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinOriflamme
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Attacking,
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 0)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
