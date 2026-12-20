// Generated from the card store by `just card header`: notes go below the end marker.
//! Devout Monk {W}
//! Creature — Human Monk Cleric, 1/1
//!
//! When this creature enters, you gain 1 life.
// End of the generated card header.
// Phase draft e9ee5d5fc3e5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DevoutMonk
    .abilities(&[when_enters(&gain_life(you(), 1))])
    .card();
