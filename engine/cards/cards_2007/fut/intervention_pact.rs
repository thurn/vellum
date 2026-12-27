// Generated from the card store by `just card header`: notes go below the end marker.
//! Intervention Pact {0}
//! Instant
//!
//! The next time a source of your choice would deal damage to you this turn, prevent that damage.
//! You gain life equal to the damage prevented this way.
//! At the beginning of your next upkeep, pay {1}{W}{W}. If you don't, you lose the game.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InterventionPact
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            prevent_next_from_chosen_source_then(2),
            delay(1),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You).next())
            .effect(&unless_pays(&lose_game(you()), you(), mana("{1}{W}{W}"))),
        Ability::replacing(&Replacement::IF_PREVENTED).effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::Carried,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
