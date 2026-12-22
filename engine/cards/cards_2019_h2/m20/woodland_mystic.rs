// Generated from the card store by `just card header`: notes go below the end marker.
//! Woodland Mystic {1}{G}
//! Creature — Elf Druid, 1/1
//!
//! {T}: Add {G}.
// End of the generated card header.
// Phase draft 79d63dbe8d54: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WoodlandMystic
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();
