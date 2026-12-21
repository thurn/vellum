// Generated from the card store by `just card header`: notes go below the end marker.
//! Wistful Selkie {G/U}{G/U}{G/U}
//! Creature — Merfolk Wizard, 2/2
//!
//! When this creature enters, draw a card.
// End of the generated card header.
// Phase draft 8eec562303c3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WistfulSelkie
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
