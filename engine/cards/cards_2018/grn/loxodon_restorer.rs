// Generated from the card store by `just card header`: notes go below the end marker.
//! Loxodon Restorer {4}{W}{W}
//! Creature — Elephant Cleric, 3/4
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! When this creature enters, you gain 4 life.
// End of the generated card header.
// Phase draft 9e4314004456: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoxodonRestorer
    .keywords(Keywords::CONVOKE)
    .abilities(&[when_enters(&gain_life(you(), 4))])
    .card();
