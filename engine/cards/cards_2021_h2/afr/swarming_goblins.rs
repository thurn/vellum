// Generated from the card store by `just card header`: notes go below the end marker.
//! Swarming Goblins {4}{R}
//! Creature — Goblin, 4/3
//!
//! When this creature enters, roll a d20.
//! 1—9 | Create a 1/1 red Goblin creature token.
//! 10—19 | Create two of those tokens.
//! 20 | Create three of those tokens.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::SwarmingGoblins
    .abilities(&[when_enters(&Effect::roll_d(
        20,
        &[
            row(1, 9, &[create_tokens(you(), &GOBLIN, 1)]),
            row(10, 19, &[create_tokens(you(), &GOBLIN, 2)]),
            row(20, 20, &[create_tokens(you(), &GOBLIN, 3)]),
        ],
    ))])
    .card()
    .creating(&[&GOBLIN]);
