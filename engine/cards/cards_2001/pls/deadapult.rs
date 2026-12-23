// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadapult {2}{R}
//! Enchantment
//!
//! {R}, Sacrifice a Zombie: This enchantment deals 2 damage to any target.
// End of the generated card header.
// Phase draft 2577fdecfc38: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Deadapult
    .abilities(&[Ability::activated(Cost::of(
        mana("{R}"),
        &[CostPart::sacrifice(Filter::Subtype(Subtype::Zombie))],
    ))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(2))])
    .card();
