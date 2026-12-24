// Generated from the card store by `just card header`: notes go below the end marker.
//! Gridlock {X}{U}
//! Instant
//!
//! Tap X target nonland permanents.
// End of the generated card header.
// Phase draft 9da273afac67: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gridlock
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
