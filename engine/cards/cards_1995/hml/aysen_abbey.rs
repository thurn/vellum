// Generated from the card store by `just card header`: notes go below the end marker.
//! Aysen Abbey
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Add {W}.
//! {2}, {T}: Add {G} or {U}.
// End of the generated card header.
// Provisional (unread 3b66fe78d56c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AysenAbbey
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::one(ManaColor::White),
        ),
        Ability::mana(
            Cost::of(mana("{2}"), &[CostPart::TAP]),
            ManaSet {
                colors: 0b01_0010,
                amount: 1,
            },
        ),
    ])
    .card();
