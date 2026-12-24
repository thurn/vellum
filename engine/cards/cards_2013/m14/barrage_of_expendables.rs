// Generated from the card store by `just card header`: notes go below the end marker.
//! Barrage of Expendables {R}
//! Enchantment
//!
//! {R}, Sacrifice a creature: This enchantment deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 9d4229728fe3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarrageOfExpendables
    .abilities(&[Ability::activated(Cost::of(
        mana("{R}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(1))])
    .card();
