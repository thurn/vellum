// Generated from the card store by `just card header`: notes go below the end marker.
//! Tempting Contract {4}
//! Artifact
//!
//! At the beginning of your upkeep, each opponent may create a Treasure token. For each opponent
//! who does, you create a Treasure token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::TemptingContract
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&Effect::Choice(
            ChoiceEffect::OfferTokensTogether {
                token: &TREASURE,
                count: Amount::Fixed(1),
            },
        )),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
