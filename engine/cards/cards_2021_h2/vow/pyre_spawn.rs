// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyre Spawn {4}{R}{R}
//! Creature — Elemental, 6/4
//!
//! When this creature dies, it deals 3 damage to any target.
// End of the generated card header.
// Phase draft fa86cc7c83d0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PyreSpawn
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])
    .card();
