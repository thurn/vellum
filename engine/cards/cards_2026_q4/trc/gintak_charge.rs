// Generated from the card store by `just card header`: notes go below the end marker.
//! Gin'tak Charge {R}
//! Sorcery
//!
//! Gin'tak Charge deals 2 damage to any target.
// End of the generated card header.
// Phase draft 0560fa69cac9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GintakCharge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .card();
