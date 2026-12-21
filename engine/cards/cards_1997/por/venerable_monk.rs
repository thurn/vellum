// Generated from the card store by `just card header`: notes go below the end marker.
//! Venerable Monk {2}{W}
//! Creature — Human Monk Cleric, 2/2
//!
//! When this creature enters, you gain 2 life.
// End of the generated card header.
// Phase draft 8741927f39bf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VenerableMonk
    .abilities(&[when_enters(&gain_life(you(), 2))])
    .card();
