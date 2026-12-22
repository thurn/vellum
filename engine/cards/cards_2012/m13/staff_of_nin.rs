// Generated from the card store by `just card header`: notes go below the end marker.
//! Staff of Nin {6}
//! Artifact
//!
//! At the beginning of your upkeep, draw a card.
//! {T}: This artifact deals 1 damage to any target.
// End of the generated card header.
// Phase draft bf466d28ded1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StaffOfNin
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&draw(you(), 1)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
