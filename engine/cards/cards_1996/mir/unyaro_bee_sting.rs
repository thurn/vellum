// Generated from the card store by `just card header`: notes go below the end marker.
//! Unyaro Bee Sting {3}{G}
//! Sorcery
//!
//! Unyaro Bee Sting deals 2 damage to any target.
// End of the generated card header.
// Phase draft 1f4001404721: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnyaroBeeSting
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .card();
