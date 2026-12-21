// Generated from the card store by `just card header`: notes go below the end marker.
//! Shu Soldier-Farmers {4}{W}
//! Creature — Human Soldier, 2/4
//!
//! When this creature enters, you gain 4 life.
// End of the generated card header.
// Phase draft 26d5c6c36898: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShuSoldierFarmers
    .abilities(&[when_enters(&gain_life(you(), 4))])
    .card();
