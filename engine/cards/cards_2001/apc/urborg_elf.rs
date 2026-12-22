// Generated from the card store by `just card header`: notes go below the end marker.
//! Urborg Elf {1}{G}
//! Creature — Elf Druid, 1/1
//!
//! {T}: Add {B}, {G}, or {U}.
// End of the generated card header.
// Phase draft a276da979890: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrborgElf
    .abilities(&[Ability::tap_for_mana(ManaSet {
        colors: 0b01_0110,
        amount: 1,
    })])
    .card();
