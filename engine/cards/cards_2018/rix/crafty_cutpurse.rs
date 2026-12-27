// Generated from the card store by `just card header`: notes go below the end marker.
//! Crafty Cutpurse {3}{U}
//! Creature — Human Pirate, 2/2
//!
//! Flash
//! When this creature enters, each token that would be created under an opponent's control this
//! turn is created under your control instead.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CraftyCutpurse
    .keywords(Keywords::FLASH)
    .abilities(&[when_enters(&replace_until(
        &Replacement::tokens_created_under(Players::EachOpponent, Players::You),
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
