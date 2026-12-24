// Generated from the card store by `just card header`: notes go below the end marker.
//! Capital City
//! Land — Town
//!
//! {T}: Add {C}.
//! {1}, {T}: Add one mana of any color.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 63950e4eccd2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CapitalCity
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        ),
        Ability::cycling(mana("{2}")),
    ])
    .card();
