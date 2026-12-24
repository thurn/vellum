// Generated from the card store by `just card header`: notes go below the end marker.
//! Makeshift Munitions {1}{R}
//! Enchantment
//!
//! {1}, Sacrifice an artifact or creature: This enchantment deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread b1557521831d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MakeshiftMunitions
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]))],
    ))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(1))])
    .card();
