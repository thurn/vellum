// Generated from the card store by `just card header`: notes go below the end marker.
//! Mai, Scornful Striker {1}{B}
//! Legendary Creature — Human Noble Ally, 2/2
//!
//! First strike
//! Whenever a player casts a noncreature spell, they lose 2 life.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaiScornfulStriker
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachPlayer, noncreature()))
            .effect(&lose_life(that_player(), 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
