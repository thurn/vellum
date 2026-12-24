// Generated from the card store by `just card header`: notes go below the end marker.
//! Koskun Keep
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Add {R}.
//! {2}, {T}: Add {B} or {G}.
// End of the generated card header.
// Provisional (unread 0bc378f31f87, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KoskunKeep
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::one(ManaColor::Red),
        ),
        Ability::mana(
            Cost::of(mana("{2}"), &[CostPart::TAP]),
            ManaSet {
                colors: 0b01_0100,
                amount: 1,
            },
        ),
    ])
    .card();
