// Generated from the card store by `just card header`: notes go below the end marker.
//! Ignoble Hierarch {G}
//! Creature — Goblin Shaman, 0/1
//!
//! Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of
//! turn.)
//! {T}: Add {B}, {R}, or {G}.
// End of the generated card header.
// Phase draft 101e7764b1d8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IgnobleHierarch
    .abilities(&[
        Ability::exalted(),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1100,
            amount: 1,
        }),
    ])
    .card();
