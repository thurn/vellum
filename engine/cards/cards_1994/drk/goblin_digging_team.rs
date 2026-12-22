// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Digging Team {R}
//! Creature — Goblin, 1/1
//!
//! {T}, Sacrifice this creature: Destroy target Wall.
// End of the generated card header.
// Phase draft 3c0514ac7f1d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinDiggingTeam
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Wall),
        ))
        .effect(&destroy(target()))])
    .card();
