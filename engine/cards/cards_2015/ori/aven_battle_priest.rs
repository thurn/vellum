// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Battle Priest {5}{W}
//! Creature — Bird Cleric, 3/3
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! When this creature enters, you gain 3 life.
// End of the generated card header.
// Phase draft 99764c178d0a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenBattlePriest
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&gain_life(you(), 3))])
    .card();
