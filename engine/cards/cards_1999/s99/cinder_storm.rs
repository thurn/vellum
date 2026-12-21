// Generated from the card store by `just card header`: notes go below the end marker.
//! Cinder Storm {6}{R}
//! Sorcery
//!
//! Cinder Storm deals 7 damage to any target.
// End of the generated card header.
// Phase draft 1317734d0142: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CinderStorm
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(7))])
    .card();
