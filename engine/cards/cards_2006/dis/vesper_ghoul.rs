// Generated from the card store by `just card header`: notes go below the end marker.
//! Vesper Ghoul {2}{B}
//! Creature — Zombie Druid, 1/1
//!
//! {T}, Pay 1 life: Add one mana of any color.
// End of the generated card header.
// Phase draft 325d1be3ca42: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VesperGhoul
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
        ManaSet::any_color(1),
    )])
    .card();
