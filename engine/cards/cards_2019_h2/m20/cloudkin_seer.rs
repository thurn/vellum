// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudkin Seer {2}{U}
//! Creature — Elemental Wizard, 2/1
//!
//! Flying
//! When this creature enters, draw a card.
// End of the generated card header.
// Phase draft fd421be250ea: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloudkinSeer
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
