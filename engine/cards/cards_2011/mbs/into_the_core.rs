// Generated from the card store by `just card header`: notes go below the end marker.
//! Into the Core {2}{R}{R}
//! Instant
//!
//! Exile two target artifacts.
// End of the generated card header.
// Phase draft 9ff6275a2438: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntoTheCore
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&exile(target()))])
    .card();
