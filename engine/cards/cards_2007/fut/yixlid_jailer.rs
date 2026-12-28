// Generated from the card store by `just card header`: notes go below the end marker.
//! Yixlid Jailer {1}{B}
//! Creature — Zombie Wizard, 2/1
//!
//! Cards in graveyards lose all abilities.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YixlidJailer
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Everywhere(Filter::InZone(Zone::Graveyard)),
        condition: None,
        modifications: &[Modification::LoseAllAbilities],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
