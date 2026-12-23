// Generated from the card store by `just card header`: notes go below the end marker.
//! Painted Bluffs
//! Land — Desert
//!
//! {T}: Add {C}.
//! {1}, {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft 5068f9401491: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PaintedBluffs
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        ),
    ])
    .card();
