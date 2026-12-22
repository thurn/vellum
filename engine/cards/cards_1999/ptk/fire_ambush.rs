// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Ambush {1}{R}
//! Sorcery
//!
//! Fire Ambush deals 3 damage to any target.
// End of the generated card header.
// Phase draft 7c81e6fd597a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireAmbush
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])
    .card();
