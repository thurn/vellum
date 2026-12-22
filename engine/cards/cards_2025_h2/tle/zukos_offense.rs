// Generated from the card store by `just card header`: notes go below the end marker.
//! Zuko's Offense {R}
//! Sorcery
//!
//! Zuko's Offense deals 2 damage to any target.
// End of the generated card header.
// Phase draft b2ae903e3179: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZukosOffense
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .card();
