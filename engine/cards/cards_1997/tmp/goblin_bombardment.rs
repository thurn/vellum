// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Bombardment {1}{R}
//! Enchantment
//!
//! Sacrifice a creature: This enchantment deals 1 damage to any target.
// End of the generated card header.
// Phase draft c2b86cfb64db: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinBombardment
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
