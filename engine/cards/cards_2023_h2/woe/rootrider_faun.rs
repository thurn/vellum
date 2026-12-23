// Generated from the card store by `just card header`: notes go below the end marker.
//! Rootrider Faun {1}{G}
//! Creature — Satyr Scout, 1/3
//!
//! {T}: Add {G}.
//! {1}, {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft 694b5a65b254: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
