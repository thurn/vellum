// Generated from the card store by `just card header`: notes go below the end marker.
//! Hurler Cyclops {3}{R}{R}
//! Creature — Cyclops, 5/4
//!
//! {1}, Sacrifice another creature: This creature deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 7d62bfed1d2a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HurlerCyclops
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
    ))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(1))])
    .card();
