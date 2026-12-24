// Generated from the card store by `just card header`: notes go below the end marker.
//! Viridian Acolyte {G}
//! Creature — Elf Shaman, 1/1
//!
//! {1}, {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 57bba09de3be, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViridianAcolyte
    .abilities(&[Ability::mana(
        Cost::of(mana("{1}"), &[CostPart::TAP]),
        ManaSet::any_color(1),
    )])
    .card();
