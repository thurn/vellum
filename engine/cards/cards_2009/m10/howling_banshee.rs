// Generated from the card store by `just card header`: notes go below the end marker.
//! Howling Banshee {2}{B}{B}
//! Creature — Spirit, 3/3
//!
//! Flying
//! When this creature enters, each player loses 3 life.
// End of the generated card header.
// Phase draft 9badf256670a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HowlingBanshee
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&lose_life(each_player(), 3))])
    .card();
