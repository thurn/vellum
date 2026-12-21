// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Blossoms {1}{G}
//! Creature — Plant Wall, 0/4
//!
//! Defender
//! When this creature enters, draw a card.
// End of the generated card header.
// Phase draft 06e0ae1f93f6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfBlossoms
    .keywords(Keywords::DEFENDER)
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
