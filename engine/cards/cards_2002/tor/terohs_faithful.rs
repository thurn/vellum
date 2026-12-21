// Generated from the card store by `just card header`: notes go below the end marker.
//! Teroh's Faithful {3}{W}
//! Creature — Human Cleric, 1/4
//!
//! When this creature enters, you gain 4 life.
// End of the generated card header.
// Phase draft 77818387d4ab: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerohsFaithful
    .abilities(&[when_enters(&gain_life(you(), 4))])
    .card();
