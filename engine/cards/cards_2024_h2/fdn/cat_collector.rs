// Generated from the card store by `just card header`: notes go below the end marker.
//! Cat Collector {2}{W}
//! Creature — Human Citizen, 3/2
//!
//! When this creature enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this
//! token: You gain 3 life.")
//! Whenever you gain life for the first time during each of your turns, create a 1/1 white Cat
//! creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use crate::tokens::FOOD;

static CAT: CardDef = Token::CatToken.card();

pub static CARD: CardDef = Printed::CatCollector
    .abilities(&[
        when_enters(&create_tokens(you(), &FOOD, 1)),
        Ability::triggered(&Trigger::YOU_GAIN_LIFE)
            .first_time_each_turn()
            .triggers_while(&Condition::TurnOf(Players::You))
            .effect(&create_tokens(you(), &CAT, 1)),
    ])
    .card()
    .creating(&[&FOOD, &CAT]);
