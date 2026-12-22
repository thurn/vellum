// Generated from the card store by `just card header`: notes go below the end marker.
//! Open Fire {2}{R}
//! Instant
//!
//! Open Fire deals 3 damage to any target.
// End of the generated card header.
// Phase draft 03297b0ec448: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OpenFire
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])
    .card();
