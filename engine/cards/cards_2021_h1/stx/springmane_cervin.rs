// Generated from the card store by `just card header`: notes go below the end marker.
//! Springmane Cervin {2}{G}
//! Creature — Elk, 3/2
//!
//! When this creature enters, you gain 2 life.
// End of the generated card header.
// Phase draft e982a966ba6c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpringmaneCervin
    .abilities(&[when_enters(&gain_life(you(), 2))])
    .card();
