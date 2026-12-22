// Generated from the card store by `just card header`: notes go below the end marker.
//! Shivan Hellkite {5}{R}{R}
//! Creature — Dragon, 5/5
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! {1}{R}: This creature deals 1 damage to any target.
// End of the generated card header.
// Phase draft 11f5b6cf744c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShivanHellkite
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{R}")))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
