// Generated from the card store by `just card header`: notes go below the end marker.
//! Barrage Ogre {3}{R}{R}
//! Creature — Ogre Warrior, 3/3
//!
//! {T}, Sacrifice an artifact: This creature deals 2 damage to any target.
// End of the generated card header.
// Phase draft 3d5f92754861: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarrageOgre
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
    ]))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(2))])
    .card();
