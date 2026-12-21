// Generated from the card store by `just card header`: notes go below the end marker.
//! Triumphant Surge {3}{W}
//! Instant
//!
//! Destroy target creature with power 4 or greater. You gain 3 life.
// End of the generated card header.
// Phase draft b6d83e73ccdc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TriumphantSurge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
        ))
        .effect(&sequence(&[destroy(target()), gain_life(you(), 3)]))])
    .card();
