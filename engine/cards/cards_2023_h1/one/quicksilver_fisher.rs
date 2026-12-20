// Generated from the card store by `just card header`: notes go below the end marker.
//! Quicksilver Fisher {3}{U}{U}
//! Creature — Phyrexian Drake, 4/3
//!
//! Flying
//! When this creature enters, draw a card, then discard a card.
// End of the generated card header.
// Phase draft 1710ba0a4bf0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuicksilverFisher
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[draw(you(), 1), discard(you(), 1)]))])
    .card();
