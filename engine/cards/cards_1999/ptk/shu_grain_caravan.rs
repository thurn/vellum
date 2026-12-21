// Generated from the card store by `just card header`: notes go below the end marker.
//! Shu Grain Caravan {2}{W}
//! Creature — Human Soldier, 2/2
//!
//! When this creature enters, you gain 2 life.
// End of the generated card header.
// Phase draft 7a27641dcdb9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShuGrainCaravan
    .abilities(&[when_enters(&gain_life(you(), 2))])
    .card();
