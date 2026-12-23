// Generated from the card store by `just card header`: notes go below the end marker.
//! Weaponize the Monsters {R}
//! Enchantment
//!
//! {2}, Sacrifice a creature: This enchantment deals 2 damage to any target.
// End of the generated card header.
// Phase draft 1d719dba4dcf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeaponizeTheMonsters
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(2))])
    .card();
