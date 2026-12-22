// Generated from the card store by `just card header`: notes go below the end marker.
//! Shock {R}
//! Instant
//!
//! Shock deals 2 damage to any target.
// End of the generated card header.
// Phase draft 01a386f985c0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Shock
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .card();
