// Generated from the card store by `just card header`: notes go below the end marker.
//! Broodwarden {3}{G}{G}
//! Creature — Eldrazi Drone, 4/4
//!
//! Eldrazi Spawn creatures you control get +2/+1.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Broodwarden
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Eldrazi),
            Filter::Subtype(Subtype::Spawn),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(2, 1)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
