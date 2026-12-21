// Generated from the card store by `just card header`: notes go below the end marker.
//! Tome Raider {2}{U}
//! Creature — Faerie, 1/1
//!
//! Flying
//! When this creature enters, draw a card.
// End of the generated card header.
// Phase draft f0efcf078dd6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TomeRaider
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
