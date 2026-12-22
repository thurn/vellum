// Generated from the card store by `just card header`: notes go below the end marker.
//! Searing Spear {1}{R}
//! Instant
//!
//! Searing Spear deals 3 damage to any target.
// End of the generated card header.
// Phase draft 0d872e67e1e7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SearingSpear
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])
    .card();
