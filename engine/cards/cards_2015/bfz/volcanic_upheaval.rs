// Generated from the card store by `just card header`: notes go below the end marker.
//! Volcanic Upheaval {3}{R}
//! Instant
//!
//! Destroy target land.
// End of the generated card header.
// Phase draft 1d1380281778: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolcanicUpheaval
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(target()))])
    .card();
