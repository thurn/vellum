// Generated from the card store by `just card header`: notes go below the end marker.
//! Blisterstick Shaman {2}{R}
//! Creature — Goblin Shaman, 2/1
//!
//! When this creature enters, it deals 1 damage to any target.
// End of the generated card header.
// Phase draft be6e708bc84f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlisterstickShaman
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
