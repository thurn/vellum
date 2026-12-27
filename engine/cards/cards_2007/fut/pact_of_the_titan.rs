// Generated from the card store by `just card header`: notes go below the end marker.
//! Pact of the Titan {0}
//! Instant
//!
//! Create a 4/4 red Giant creature token.
//! At the beginning of your next upkeep, pay {4}{R}. If you don't, you lose the game.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Pact of the Titan
static GIANT: CardDef = Token::GiantToken.card();

pub static CARD: CardDef = Printed::PactOfTheTitan
    .abilities(&[
        Ability::spell().effect(&sequence(&[create_tokens(you(), &GIANT, 1), delay(1)])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You).next())
            .effect(&unless_pays(&lose_game(you()), you(), mana("{4}{R}"))),
    ])
    .card()
    .creating(&[&GIANT]);
