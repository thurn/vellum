// Generated from the card store by `just card header`: notes go below the end marker.
//! Carven Caryatid {1}{G}{G}
//! Creature — Spirit, 2/5
//!
//! Defender (This creature can't attack.)
//! When this creature enters, draw a card.
// End of the generated card header.
// Phase draft 7c6363d64648: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarvenCaryatid
    .keywords(Keywords::DEFENDER)
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
