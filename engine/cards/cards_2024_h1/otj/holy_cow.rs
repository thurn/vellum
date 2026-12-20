// Generated from the card store by `just card header`: notes go below the end marker.
//! Holy Cow {2}{W}
//! Creature — Ox Angel, 2/2
//!
//! Flash
//! Flying
//! When this creature enters, you gain 2 life and scry 1. (Look at the top card of your library.
//! You may put that card on the bottom.)
// End of the generated card header.
// Phase draft 805721f630ab: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HolyCow
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[when_enters(&sequence(&[
        gain_life(you(), 2),
        scry(you(), 1),
    ]))])
    .card();
