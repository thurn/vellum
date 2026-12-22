// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Blast {3}{R}
//! Instant
//!
//! Lightning Blast deals 4 damage to any target.
// End of the generated card header.
// Phase draft 00930c2178cc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningBlast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(4))])
    .card();
