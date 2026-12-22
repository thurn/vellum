// Generated from the card store by `just card header`: notes go below the end marker.
//! Scorching Spear {R}
//! Sorcery
//!
//! Scorching Spear deals 1 damage to any target.
// End of the generated card header.
// Phase draft 07342a368a09: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScorchingSpear
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
