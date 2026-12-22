// Generated from the card store by `just card header`: notes go below the end marker.
//! Friendly Teddy {2}
//! Artifact Creature — Bear Toy, 2/2
//!
//! When this creature dies, each player draws a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FriendlyTeddy
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(Players::EachPlayer, 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
