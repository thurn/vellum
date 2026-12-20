// Generated from the card store by `just card header`: notes go below the end marker.
//! Pale Rider of Trostad {1}{B}
//! Creature — Spirit, 3/3
//!
//! Skulk (This creature can't be blocked by creatures with greater power.)
//! When this creature enters, discard a card.
// End of the generated card header.
// Phase draft 606f06cb4223: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PaleRiderOfTrostad
    .keywords(Keywords::SKULK)
    .abilities(&[when_enters(&discard(you(), 1))])
    .card();
