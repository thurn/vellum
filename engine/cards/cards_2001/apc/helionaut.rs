// Generated from the card store by `just card header`: notes go below the end marker.
//! Helionaut {2}{W}
//! Creature — Human Soldier, 1/2
//!
//! Flying
//! {1}, {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft a4f5a818aebb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Helionaut
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::mana(
        Cost::of(mana("{1}"), &[CostPart::TAP]),
        ManaSet::any_color(1),
    )])
    .card();
