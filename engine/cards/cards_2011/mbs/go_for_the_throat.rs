// Generated from the card store by `just card header`: notes go below the end marker.
//! Go for the Throat {1}{B}
//! Instant
//!
//! Destroy target nonartifact creature.
// End of the generated card header.
// Phase draft b69d82d0b0a6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoForTheThroat
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Types(Types::ARTIFACT)),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
