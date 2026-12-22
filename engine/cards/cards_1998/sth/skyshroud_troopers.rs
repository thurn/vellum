// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyshroud Troopers {3}{G}
//! Creature — Elf Druid Warrior, 3/3
//!
//! {T}: Add {G}.
// End of the generated card header.
// Phase draft 5ac13d6e6959: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyshroudTroopers
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();
