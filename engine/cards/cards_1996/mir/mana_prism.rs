// Generated from the card store by `just card header`: notes go below the end marker.
//! Mana Prism {3}
//! Artifact
//!
//! {T}: Add {C}.
//! {1}, {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft 23ca16acd730: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManaPrism
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        ),
    ])
    .card();
