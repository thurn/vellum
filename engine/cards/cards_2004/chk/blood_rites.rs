// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Rites {3}{R}{R}
//! Enchantment
//!
//! {1}{R}, Sacrifice a creature: This enchantment deals 2 damage to any target.
// End of the generated card header.
// Phase draft 366441b77f01: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodRites
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{R}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(2))])
    .card();
