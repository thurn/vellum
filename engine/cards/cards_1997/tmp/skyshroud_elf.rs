// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyshroud Elf {1}{G}
//! Creature — Elf Druid, 1/1
//!
//! {T}: Add {G}.
//! {1}: Add {R} or {W}.
// End of the generated card header.
// Provisional (unread 47e3426ea43b, rulings, ui): `just set debt` says what is left to settle.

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
