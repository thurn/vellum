// Generated from the card store by `just card header`: notes go below the end marker.
//! Galadhrim Guide {3}{G}
//! Creature — Elf Scout, 3/4
//!
//! When this creature enters, scry 2.
// End of the generated card header.
// Phase draft 14469cd887a3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GaladhrimGuide
    .abilities(&[when_enters(&scry(you(), 2))])
    .card();
