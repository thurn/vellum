// Generated from the card store by `just card header`: notes go below the end marker.
//! Makeshift Munitions {1}{R}
//! Enchantment
//!
//! {1}, Sacrifice an artifact or creature: This enchantment deals 1 damage to any target.
// End of the generated card header.
// Phase draft b1557521831d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
