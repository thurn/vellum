// Generated from the card store by `just card header`: notes go below the end marker.
//! Nomadic Elf {1}{G}
//! Creature — Elf Nomad, 2/2
//!
//! {1}{G}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 6f8d412aab5a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NomadicElf
    .abilities(&[Ability::mana(
        Cost::mana(mana("{1}{G}")),
        ManaSet::any_color(1),
    )])
    .card();
