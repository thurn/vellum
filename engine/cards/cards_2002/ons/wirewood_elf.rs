// Generated from the card store by `just card header`: notes go below the end marker.
//! Wirewood Elf {1}{G}
//! Creature — Elf Druid, 1/2
//!
//! {T}: Add {G}.
// End of the generated card header.
// Phase draft 99fba1ec9b95: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WirewoodElf
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();
