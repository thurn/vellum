// Generated from the card store by `just card header`: notes go below the end marker.
//! Edge Rover {G}
//! Artifact Creature — Robot Scout, 2/2
//!
//! Reach
//! When this creature dies, each player creates a Lander token. (It's an artifact with "{2}, {T},
//! Sacrifice this token: Search your library for a basic land card, put it onto the battlefield
//! tapped, then shuffle.")
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::LANDER;

pub static CARD: CardDef = Printed::EdgeRover
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(
        each_player(),
        &LANDER,
        1,
    ))])
    .card()
    .creating(&[&LANDER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
