// Generated from the card store by `just card header`: notes go below the end marker.
//! Rotcrown Ghoul {4}{U}
//! Creature — Zombie, 3/3
//!
//! When this creature dies, target player mills five cards.
// End of the generated card header.
// Phase draft fa147d3d0bc0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RotcrownGhoul
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 5))])
    .card();
