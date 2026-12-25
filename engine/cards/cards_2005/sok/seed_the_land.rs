// Generated from the card store by `just card header`: notes go below the end marker.
//! Seed the Land {2}{G}{G}
//! Enchantment
//!
//! Whenever a land enters, its controller creates a 1/1 green Snake creature token.
// End of the generated card header.
// Provisional (unread d187874b483f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Seed the Land
static SNAKE: CardDef = Token::SnakeToken.card();

pub static CARD: CardDef = Printed::SeedTheLand
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::A(Filter::Types(Types::LAND)),
            )
        },
    )
    .effect(&create_tokens(controller_of(that_card()), &SNAKE, 1))])
    .card()
    .creating(&[&SNAKE]);
