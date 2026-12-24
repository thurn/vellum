// Generated from the card store by `just card header`: notes go below the end marker.
//! Snake Pit {3}{G}
//! Enchantment
//!
//! Whenever an opponent casts a blue or black spell, you may create a 1/1 green Snake creature
//! token.
// End of the generated card header.
// Provisional (unread da60dddbcae0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Snake Pit
static SNAKE: CardDef = Token::SnakeToken.card();

pub static CARD: CardDef = Printed::SnakePit
    .abilities(&[Ability::triggered(
        &const {
            Trigger::casts(
                Players::EachOpponent,
                Filter::Colors(Colors::BLUE.union(Colors::BLACK)),
            )
        },
    )
    .effect(&may(you(), &create_tokens(you(), &SNAKE, 1)))])
    .card()
    .creating(&[&SNAKE]);
