// Generated from the card store by `just card header`: notes go below the end marker.
//! Wirewood Elf {1}{G}
//! Creature — Elf Druid, 1/2
//!
//! {T}: Add {G}.
// End of the generated card header.
// Provisional (unread 99fba1ec9b95, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WirewoodElf
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();
