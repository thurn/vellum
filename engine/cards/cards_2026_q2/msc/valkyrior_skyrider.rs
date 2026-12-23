// Generated from the card store by `just card header`: notes go below the end marker.
//! Valkyrior Skyrider {4}{W}
//! Creature — God Warrior Hero, 3/4
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! When this creature enters, you gain 4 life.
// End of the generated card header.
// Phase draft 699cc6c2cc31: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ValkyriorSkyrider
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&gain_life(you(), 4))])
    .card();
