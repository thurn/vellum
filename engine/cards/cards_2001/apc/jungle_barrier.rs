// Generated from the card store by `just card header`: notes go below the end marker.
//! Jungle Barrier {2}{G}{U}
//! Creature — Plant Wall, 2/6
//!
//! Defender (This creature can't attack.)
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (unread 5b2ef0072103, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JungleBarrier
    .keywords(Keywords::DEFENDER)
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
