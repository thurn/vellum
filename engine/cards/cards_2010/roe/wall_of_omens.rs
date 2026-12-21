// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Omens {1}{W}
//! Creature — Wall, 0/4
//!
//! Defender
//! When this creature enters, draw a card.
// End of the generated card header.
// Phase draft affdb7cf79f2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfOmens
    .keywords(Keywords::DEFENDER)
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
