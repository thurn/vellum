// Generated from the card store by `just card header`: notes go below the end marker.
//! Sheoldred's Headcleaver {3}{B}
//! Creature — Phyrexian Warrior, 2/4
//!
//! Menace
//! Toxic 2 (Players dealt combat damage by this creature also get two poison counters.)
// End of the generated card header.
// Provisional (unread 6b2cd96fdd41, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SheoldredsHeadcleaver
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::toxic(2)])
    .card();
