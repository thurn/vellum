// Generated from the card store by `just card header`: notes go below the end marker.
//! Viridian Acolyte {G}
//! Creature — Elf Shaman, 1/1
//!
//! {1}, {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft 57bba09de3be: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViridianAcolyte
    .abilities(&[Ability::mana(
        Cost::of(mana("{1}"), &[CostPart::TAP]),
        ManaSet::any_color(1),
    )])
    .card();
