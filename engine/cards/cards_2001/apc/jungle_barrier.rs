// Generated from the card store by `just card header`: notes go below the end marker.
//! Jungle Barrier {2}{G}{U}
//! Creature — Plant Wall, 2/6
//!
//! Defender (This creature can't attack.)
//! When this creature enters, draw a card.
// End of the generated card header.
// Phase draft 5b2ef0072103: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JungleBarrier
    .keywords(Keywords::DEFENDER)
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
