// Generated from the card store by `just card header`: notes go below the end marker.
//! Barrage of Expendables {R}
//! Enchantment
//!
//! {R}, Sacrifice a creature: This enchantment deals 1 damage to any target.
// End of the generated card header.
// Phase draft 9d4229728fe3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarrageOfExpendables
    .abilities(&[Ability::activated(Cost::of(
        mana("{R}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(1))])
    .card();
