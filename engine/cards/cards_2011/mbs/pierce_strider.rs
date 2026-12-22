// Generated from the card store by `just card header`: notes go below the end marker.
//! Pierce Strider {4}
//! Artifact Creature — Phyrexian Construct, 3/3
//!
//! When this creature enters, target opponent loses 3 life.
// End of the generated card header.
// Phase draft 9cfaa4d50d7d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PierceStrider
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&lose_life(target_player(), 3))])
    .card();
