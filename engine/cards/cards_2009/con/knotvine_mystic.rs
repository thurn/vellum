// Generated from the card store by `just card header`: notes go below the end marker.
//! Knotvine Mystic {R}{G}{W}
//! Creature — Elf Druid, 2/2
//!
//! {1}, {T}: Add {R}{G}{W}.
// End of the generated card header.
// Provisional (unread 0b180ed537c1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnotvineMystic
    .abilities(&[Ability::mana_of(
        Cost::of(mana("{1}"), &[CostPart::TAP]),
        &[
            Term::one(ManaColor::Red),
            Term::one(ManaColor::Green),
            Term::one(ManaColor::White),
        ],
    )])
    .card();
