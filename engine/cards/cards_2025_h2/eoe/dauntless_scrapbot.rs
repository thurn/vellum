// Generated from the card store by `just card header`: notes go below the end marker.
//! Dauntless Scrapbot {3}
//! Artifact Creature — Robot, 3/1
//!
//! When this creature enters, exile each opponent's graveyard. Create a Lander token. (It's an
//! artifact with "{2}, {T}, Sacrifice this token: Search your library for a basic land card, put it
//! onto the battlefield tapped, then shuffle.")
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::LANDER;

pub static CARD: CardDef = Printed::DauntlessScrapbot
    .abilities(&[when_enters(&sequence(&[
        exile(graveyard_of(&Players::EachOpponent)),
        create_tokens(you(), &LANDER, 1),
    ]))])
    .card()
    .creating(&[&LANDER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
