// Generated from the card store by `just card header`: notes go below the end marker.
//! Garrison Excavator {3}{R}
//! Creature — Orc Sorcerer, 3/4
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever one or more cards leave your graveyard, create a 2/2 red and white Spirit creature
//! token.
// End of the generated card header.
// Provisional (unread 8c6874f2fe4e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Garrison Excavator
static SPIRIT: CardDef = Token::SpiritTokenWr22.card();

pub static CARD: CardDef = Printed::GarrisonExcavator
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(
        &const { Trigger::leaves_graveyard(Players::You, Filter::Any).batched() },
    )
    .effect(&create_tokens(you(), &SPIRIT, 1))])
    .card()
    .creating(&[&SPIRIT]);
