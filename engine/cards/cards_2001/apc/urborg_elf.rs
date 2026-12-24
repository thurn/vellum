// Generated from the card store by `just card header`: notes go below the end marker.
//! Urborg Elf {1}{G}
//! Creature — Elf Druid, 1/1
//!
//! {T}: Add {B}, {G}, or {U}.
// End of the generated card header.
// Provisional (unread a276da979890, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrborgElf
    .abilities(&[Ability::tap_for_mana(ManaSet {
        colors: 0b01_0110,
        amount: 1,
    })])
    .card();
