// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Omens {1}{W}
//! Creature — Wall, 0/4
//!
//! Defender
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (unread affdb7cf79f2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfOmens
    .keywords(Keywords::DEFENDER)
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
