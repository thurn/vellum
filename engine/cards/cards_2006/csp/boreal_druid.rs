// Generated from the card store by `just card header`: notes go below the end marker.
//! Boreal Druid {G}
//! Snow Creature — Elf Druid, 1/1
//!
//! {T}: Add {C}.
// End of the generated card header.
// Phase draft 342c40a5718d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorealDruid
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))])
    .card();
