// Generated from the card store by `just card header`: notes go below the end marker.
//! Sage's Row Savant {1}{U}
//! Creature — Vedalken Wizard, 2/1
//!
//! When this creature enters, scry 2.
// End of the generated card header.
// Phase draft e74c6a58f9a9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SagesRowSavant
    .abilities(&[when_enters(&scry(you(), 2))])
    .card();
