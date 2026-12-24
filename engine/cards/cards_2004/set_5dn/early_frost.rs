// Generated from the card store by `just card header`: notes go below the end marker.
//! Early Frost {1}{U}
//! Instant
//!
//! Tap up to three target lands.
// End of the generated card header.
// Phase draft ae8d413ec034: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EarlyFrost
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            3,
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
