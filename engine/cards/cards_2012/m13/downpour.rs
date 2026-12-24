// Generated from the card store by `just card header`: notes go below the end marker.
//! Downpour {1}{U}
//! Instant
//!
//! Tap up to three target creatures.
// End of the generated card header.
// Phase draft 4c8850b97d5b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Downpour
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            3,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
