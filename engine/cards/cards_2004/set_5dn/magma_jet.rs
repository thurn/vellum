// Generated from the card store by `just card header`: notes go below the end marker.
//! Magma Jet {1}{R}
//! Instant
//!
//! Magma Jet deals 2 damage to any target. Scry 2.
// End of the generated card header.
// Phase draft daa28e8c3996: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagmaJet
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[deal_damage_to_any_target(2), scry(you(), 2)]))])
    .card();
