// Generated from the card store by `just card header`: notes go below the end marker.
//! Lat-Nam's Legacy {1}{U}
//! Instant
//!
//! Shuffle a card from your hand into your library. If you do, draw two cards at the beginning of
//! the next turn's upkeep.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LatNamsLegacy
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            choose(
                you(),
                hand_of(&Players::You),
                Prompt::new(Purpose::Choose).most(1),
            ),
            shuffle_into(you(), those()),
            if_then(if_you_do(), &delay(1)),
        ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
