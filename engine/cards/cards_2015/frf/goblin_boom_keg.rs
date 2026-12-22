// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Boom Keg {4}
//! Artifact
//!
//! At the beginning of your upkeep, sacrifice this artifact.
//! When this artifact is put into a graveyard from the battlefield, it deals 3 damage to any
//! target.
// End of the generated card header.
// Phase draft 2dbe3b4dbf06: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinBoomKeg
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&sacrifice(this())),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
    ])
    .card();
