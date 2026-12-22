// Generated from the card store by `just card header`: notes go below the end marker.
//! Searing Wind {8}{R}
//! Instant
//!
//! Searing Wind deals 10 damage to any target.
// End of the generated card header.
// Phase draft 6dc25174d810: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SearingWind
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(10))])
    .card();
