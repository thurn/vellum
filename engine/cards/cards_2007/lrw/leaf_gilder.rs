// Generated from the card store by `just card header`: notes go below the end marker.
//! Leaf Gilder {1}{G}
//! Creature — Elf Druid, 2/1
//!
//! {T}: Add {G}.
// End of the generated card header.
// Phase draft d4ae7b97c7e2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeafGilder
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();
