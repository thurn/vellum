// Generated from the card store by `just card header`: notes go below the end marker.
//! Capital City
//! Land — Town
//!
//! {T}: Add {C}.
//! {1}, {T}: Add one mana of any color.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 63950e4eccd2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
