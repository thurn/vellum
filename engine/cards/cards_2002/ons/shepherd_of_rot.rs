// Generated from the card store by `just card header`: notes go below the end marker.
//! Shepherd of Rot {1}{B}
//! Creature — Zombie Cleric, 1/1
//!
//! {T}: Each player loses 1 life for each Zombie on the battlefield.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShepherdOfRot
    .abilities(&[Ability::activated(Cost::TAP).effect(&Effect::LoseLife {
        player: each_player(),
        amount: Amount::Count(&permanents(Filter::Subtype(Subtype::Zombie))),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
