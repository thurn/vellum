// Generated from the card store by `just card header`: notes go below the end marker.
//! Infectious Host {2}{B}
//! Creature — Zombie, 1/1
//!
//! When this creature dies, target player loses 2 life.
// End of the generated card header.
// Phase draft be56b7c3bc42: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfectiousHost
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::player())
        .effect(&lose_life(target_player(), 2))])
    .card();
