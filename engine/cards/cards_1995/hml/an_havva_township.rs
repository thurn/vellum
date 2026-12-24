// Generated from the card store by `just card header`: notes go below the end marker.
//! An-Havva Township
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Add {G}.
//! {2}, {T}: Add {R} or {W}.
// End of the generated card header.
// Provisional (unread 8a76b8453191, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnHavvaTownship
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::one(ManaColor::Green),
        ),
        Ability::mana(
            Cost::of(mana("{2}"), &[CostPart::TAP]),
            ManaSet {
                colors: 0b00_1001,
                amount: 1,
            },
        ),
    ])
    .card();
