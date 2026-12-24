// Generated from the card store by `just card header`: notes go below the end marker.
//! Tyrranax Atrocity {3}{G}{G}
//! Creature — Phyrexian Dinosaur, 4/4
//!
//! Haste
//! Toxic 3 (Players dealt combat damage by this creature also get three poison counters.)
// End of the generated card header.
// Provisional (unread d97ff4fc5f89, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TyrranaxAtrocity
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::toxic(3)])
    .card();
