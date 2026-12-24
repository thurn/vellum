// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Rites {3}{R}{R}
//! Enchantment
//!
//! {1}{R}, Sacrifice a creature: This enchantment deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread 366441b77f01, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodRites
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{R}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(2))])
    .card();
