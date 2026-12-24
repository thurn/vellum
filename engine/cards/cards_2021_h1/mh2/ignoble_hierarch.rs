// Generated from the card store by `just card header`: notes go below the end marker.
//! Ignoble Hierarch {G}
//! Creature — Goblin Shaman, 0/1
//!
//! Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of
//! turn.)
//! {T}: Add {B}, {R}, or {G}.
// End of the generated card header.
// Provisional (unread 101e7764b1d8, rulings, ui): `just set debt` says what is left to settle.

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
