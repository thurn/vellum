// Generated from the card store by `just card header`: notes go below the end marker.
//! Kavu Climber {3}{G}{G}
//! Creature — Kavu, 3/3
//!
//! When this creature enters, draw a card.
// End of the generated card header.
// Phase draft 2ef237dc1e96: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KavuClimber
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
