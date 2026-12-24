// Generated from the card store by `just card header`: notes go below the end marker.
//! Carven Caryatid {1}{G}{G}
//! Creature — Spirit, 2/5
//!
//! Defender (This creature can't attack.)
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (unread 7c6363d64648, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarvenCaryatid
    .keywords(Keywords::DEFENDER)
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
