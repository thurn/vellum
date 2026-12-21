// Generated from the card store by `just card header`: notes go below the end marker.
//! Spirited Companion {1}{W}
//! Enchantment Creature — Dog, 1/1
//!
//! When this creature enters, draw a card.
// End of the generated card header.
// Phase draft 6fb588cc1cd5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiritedCompanion
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
