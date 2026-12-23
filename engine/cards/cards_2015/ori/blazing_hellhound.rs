// Generated from the card store by `just card header`: notes go below the end marker.
//! Blazing Hellhound {2}{B}{R}
//! Creature — Elemental Dog, 4/3
//!
//! {1}, Sacrifice another creature: This creature deals 1 damage to any target.
// End of the generated card header.
// Phase draft 40317f485322: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlazingHellhound
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
    ))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(1))])
    .card();
