// Generated from the card store by `just card header`: notes go below the end marker.
//! Indentured Djinn {1}{U}{U}
//! Creature — Djinn, 4/4
//!
//! Flying
//! When this creature enters, each other player may draw up to three cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IndenturedDjinn
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&draw_up_to(
        Players::EachOther(&Players::You),
        3,
    ))])
    .card();
