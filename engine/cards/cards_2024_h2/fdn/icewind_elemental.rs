// Generated from the card store by `just card header`: notes go below the end marker.
//! Icewind Elemental {4}{U}
//! Creature — Elemental, 3/4
//!
//! Flying
//! When this creature enters, draw a card, then discard a card.
// End of the generated card header.
// Phase draft 7ae9fdfc1555: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IcewindElemental
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[draw(you(), 1), discard(you(), 1)]))])
    .card();
