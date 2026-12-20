// Generated from the card store by `just card header`: notes go below the end marker.
//! Infernal Grasp {1}{B}
//! Instant
//!
//! Destroy target creature. You lose 2 life.
// End of the generated card header.
// Phase draft b9b47dfa9d1d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfernalGrasp
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[destroy(target()), lose_life(you(), 2)]))])
    .card();
