// Generated from the card store by `just card header`: notes go below the end marker.
//! Sheoldred's Headcleaver {3}{B}
//! Creature — Phyrexian Warrior, 2/4
//!
//! Menace
//! Toxic 2 (Players dealt combat damage by this creature also get two poison counters.)
// End of the generated card header.
// Phase draft 6b2cd96fdd41: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SheoldredsHeadcleaver
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::toxic(2)])
    .card();
