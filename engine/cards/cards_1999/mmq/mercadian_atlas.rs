// Generated from the card store by `just card header`: notes go below the end marker.
//! Mercadian Atlas {5}
//! Artifact — Book
//!
//! At the beginning of your end step, if you didn't play a land this turn, you may draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MercadianAtlas
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Not(&Condition::PlayedLandThisTurn))
            .effect(&may(you(), &draw(you(), 1))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
