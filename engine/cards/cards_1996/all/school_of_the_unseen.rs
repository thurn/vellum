// Generated from the card store by `just card header`: notes go below the end marker.
//! School of the Unseen
//! Land
//!
//! {T}: Add {C}.
//! {2}, {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft 380d2b8e0b56: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SchoolOfTheUnseen
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of(mana("{2}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        ),
    ])
    .card();
