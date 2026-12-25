// Generated from the card store by `just card header`: notes go below the end marker.
//! Scheming Aspirant {1}{B}
//! Creature — Phyrexian Advisor, 1/3
//!
//! Whenever you proliferate, each opponent loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SchemingAspirant
    .abilities(&[
        Ability::triggered(&Trigger::proliferates(Players::You)).effect(&sequence(&[
            lose_life(each_opponent(), 2),
            gain_life(you(), 2),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
