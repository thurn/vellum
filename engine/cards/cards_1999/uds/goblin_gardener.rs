// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Gardener {3}{R}
//! Creature — Goblin, 2/1
//!
//! When this creature dies, destroy target land.
// End of the generated card header.
// Phase draft 8226b82e4319: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinGardener
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(target()))])
    .card();
