// Generated from the card store by `just card header`: notes go below the end marker.
//! Laboratory Brute {3}{U}
//! Creature — Zombie Horror, 3/3
//!
//! When this creature enters, mill four cards.
// End of the generated card header.
// Phase draft d2b7f22652be: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LaboratoryBrute
    .abilities(&[when_enters(&mill(you(), 4))])
    .card();
