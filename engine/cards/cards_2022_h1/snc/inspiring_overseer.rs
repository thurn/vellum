// Generated from the card store by `just card header`: notes go below the end marker.
//! Inspiring Overseer {2}{W}
//! Creature — Angel Cleric, 2/1
//!
//! Flying
//! When this creature enters, you gain 1 life and draw a card.
// End of the generated card header.
// Provisional (unread 84065a9c8e7c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InspiringOverseer
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        gain_life(you(), 1),
        draw(you(), 1),
    ]))])
    .card();
