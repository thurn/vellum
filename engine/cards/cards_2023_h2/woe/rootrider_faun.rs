// Generated from the card store by `just card header`: notes go below the end marker.
//! Rootrider Faun {1}{G}
//! Creature — Satyr Scout, 1/3
//!
//! {T}: Add {G}.
//! {1}, {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 694b5a65b254, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RootriderFaun
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        ),
    ])
    .card();
