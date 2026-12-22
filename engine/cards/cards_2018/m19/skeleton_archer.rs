// Generated from the card store by `just card header`: notes go below the end marker.
//! Skeleton Archer {3}{B}
//! Creature — Skeleton Archer, 3/3
//!
//! When this creature enters, it deals 1 damage to any target.
// End of the generated card header.
// Phase draft 6d41bf620214: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkeletonArcher
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
