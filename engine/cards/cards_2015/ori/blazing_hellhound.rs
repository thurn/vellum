// Generated from the card store by `just card header`: notes go below the end marker.
//! Blazing Hellhound {2}{B}{R}
//! Creature — Elemental Dog, 4/3
//!
//! {1}, Sacrifice another creature: This creature deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 40317f485322, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlazingHellhound
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
    ))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(1))])
    .card();
