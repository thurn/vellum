// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyshroud Elf {1}{G}
//! Creature — Elf Druid, 1/1
//!
//! {T}: Add {G}.
//! {1}: Add {R} or {W}.
// End of the generated card header.
// Phase draft 47e3426ea43b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyshroudElf
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::mana(
            Cost::mana(mana("{1}")),
            ManaSet {
                colors: 0b00_1001,
                amount: 1,
            },
        ),
    ])
    .card();
