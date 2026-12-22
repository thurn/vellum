// Generated from the card store by `just card header`: notes go below the end marker.
//! Hornet Sting {G}
//! Instant
//!
//! Hornet Sting deals 1 damage to any target.
// End of the generated card header.
// Phase draft f19901d7da04: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HornetSting
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
