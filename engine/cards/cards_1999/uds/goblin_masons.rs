// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Masons {1}{R}
//! Creature — Goblin, 2/1
//!
//! When this creature dies, destroy target Wall.
// End of the generated card header.
// Phase draft a5a84f8c9e1a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinMasons
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Wall),
        ))
        .effect(&destroy(target()))])
    .card();
