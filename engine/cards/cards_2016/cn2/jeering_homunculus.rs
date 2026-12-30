// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeering Homunculus {1}{U}
//! Creature — Homunculus, 0/4
//!
//! When this creature enters, you may goad target creature. (Until your next turn, that creature
//! attacks each combat if able and attacks a player other than you if able.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JeeringHomunculus
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&may(you(), &goad(target())))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
