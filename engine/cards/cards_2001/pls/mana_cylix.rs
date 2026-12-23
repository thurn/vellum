// Generated from the card store by `just card header`: notes go below the end marker.
//! Mana Cylix {1}
//! Artifact
//!
//! {1}, {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft 7d4756da3183: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManaCylix
    .abilities(&[Ability::mana(
        Cost::of(mana("{1}"), &[CostPart::TAP]),
        ManaSet::any_color(1),
    )])
    .card();
