// Generated from the card store by `just card header`: notes go below the end marker.
//! Spark Jolt {R}
//! Instant
//!
//! Spark Jolt deals 1 damage to any target. Scry 1. (Look at the top card of your library. You may
//! put that card on the bottom.)
// End of the generated card header.
// Phase draft 66ccfd8920e7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SparkJolt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[deal_damage_to_any_target(1), scry(you(), 1)]))])
    .card();
