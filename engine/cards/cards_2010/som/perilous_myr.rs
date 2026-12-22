// Generated from the card store by `just card header`: notes go below the end marker.
//! Perilous Myr {2}
//! Artifact Creature — Phyrexian Myr, 1/1
//!
//! When this creature dies, it deals 2 damage to any target.
// End of the generated card header.
// Phase draft dd4ae412302e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PerilousMyr
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .card();
