// Generated from the card store by `just card header`: notes go below the end marker.
//! Excavation Mole {2}{G}
//! Creature — Mole, 3/3
//!
//! Trample
//! When this creature enters, mill three cards.
// End of the generated card header.
// Phase draft 89f926b0ec97: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExcavationMole
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&mill(you(), 3))])
    .card();
