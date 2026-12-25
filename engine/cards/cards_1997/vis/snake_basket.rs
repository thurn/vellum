// Generated from the card store by `just card header`: notes go below the end marker.
//! Snake Basket {4}
//! Artifact
//!
//! {X}, Sacrifice this artifact: Create X 1/1 green Snake creature tokens. Activate only as a
//! sorcery.
// End of the generated card header.
// Provisional (unread 84e4dc9a6a09, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Snake Basket
static SNAKE: CardDef = Token::SnakeToken.card();

pub static CARD: CardDef = Printed::SnakeBasket
    .abilities(&[
        Ability::activated(Cost::of(mana("{X}"), &[CostPart::SACRIFICE]))
            .as_a_sorcery()
            .effect(&create_tokens_arriving(
                you(),
                &SNAKE,
                Amount::X,
                Arrival::NONE,
            )),
    ])
    .card()
    .creating(&[&SNAKE]);
