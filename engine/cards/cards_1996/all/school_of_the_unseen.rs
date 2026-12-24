// Generated from the card store by `just card header`: notes go below the end marker.
//! School of the Unseen
//! Land
//!
//! {T}: Add {C}.
//! {2}, {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 380d2b8e0b56, rulings, ui): `just set debt` says what is left to settle.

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
