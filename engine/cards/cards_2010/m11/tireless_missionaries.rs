// Generated from the card store by `just card header`: notes go below the end marker.
//! Tireless Missionaries {4}{W}
//! Creature — Human Cleric, 2/3
//!
//! When this creature enters, you gain 3 life.
// End of the generated card header.
// Phase draft 980dc5c04d21: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TirelessMissionaries
    .abilities(&[when_enters(&gain_life(you(), 3))])
    .card();
