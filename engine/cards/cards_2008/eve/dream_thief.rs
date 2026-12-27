// Generated from the card store by `just card header`: notes go below the end marker.
//! Dream Thief {2}{U}
//! Creature — Faerie Rogue, 2/1
//!
//! Flying
//! When this creature enters, draw a card if you've cast another blue spell this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamThief
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&if_then(
        Condition::CastAnother(&Filter::Colors(Colors::BLUE)),
        &draw(you(), 1),
    ))])
    .card();
