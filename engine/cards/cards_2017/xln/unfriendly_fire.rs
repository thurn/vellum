// Generated from the card store by `just card header`: notes go below the end marker.
//! Unfriendly Fire {4}{R}
//! Instant
//!
//! Unfriendly Fire deals 4 damage to any target.
// End of the generated card header.
// Phase draft 204684f1aaa6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnfriendlyFire
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(4))])
    .card();
