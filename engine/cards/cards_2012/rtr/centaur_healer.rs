// Generated from the card store by `just card header`: notes go below the end marker.
//! Centaur Healer {1}{G}{W}
//! Creature — Centaur Cleric, 3/3
//!
//! When this creature enters, you gain 3 life.
// End of the generated card header.
// Phase draft 3a22950ad1a2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CentaurHealer
    .abilities(&[when_enters(&gain_life(you(), 3))])
    .card();
