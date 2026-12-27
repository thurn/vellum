// Generated from the card store by `just card header`: notes go below the end marker.
//! Bestial Menace {3}{G}{G}
//! Sorcery
//!
//! Create a 1/1 green Snake creature token, a 2/2 green Wolf creature token, and a 3/3 green
//! Elephant creature token.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Bestial Menace
static SNAKE: CardDef = Token::SnakeToken.card();
static WOLF: CardDef = Token::WolfToken.card();
static ELEPHANT: CardDef = Token::ElephantToken.card();

pub static CARD: CardDef = Printed::BestialMenace
    .abilities(&[Ability::spell().effect(&create_tokens_together(
        you(),
        &[(&SNAKE, 1), (&WOLF, 1), (&ELEPHANT, 1)],
    ))])
    .card()
    .creating(&[&SNAKE, &WOLF, &ELEPHANT]);
