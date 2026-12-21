// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadeye Duelist {1}{R}
//! Creature — Human Assassin, 1/3
//!
//! Reach
//! {1}, {T}: This creature deals 1 damage to target opponent.
// End of the generated card header.
// Phase draft 47b86f9cbd97: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadeyeDuelist
    .keywords(Keywords::REACH)
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::opponent())
            .effect(&deal_damage_to(target_player(), 1))],
    )
    .card();
