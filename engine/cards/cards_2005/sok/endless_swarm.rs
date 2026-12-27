// Generated from the card store by `just card header`: notes go below the end marker.
//! Endless Swarm {5}{G}{G}{G}
//! Sorcery
//!
//! Create a 1/1 green Snake creature token for each card in your hand.
//! Epic (For the rest of the game, you can't cast spells. At the beginning of each of your upkeeps,
//! copy this spell except for its epic ability.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Endless Swarm
static SNAKE: CardDef = Token::SnakeToken.card();

pub static CARD: CardDef = Printed::EndlessSwarm
    .abilities(&[
        Ability::spell().effect(&create_tokens_arriving(
            you(),
            &SNAKE,
            Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
            Arrival::NONE,
        )),
        Ability::epic(),
    ])
    .card()
    .creating(&[&SNAKE]);
