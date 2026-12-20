// Generated from the card store by `just card header`: notes go below the end marker.
//! Verdigris {2}{G}
//! Instant
//!
//! Destroy target artifact.
// End of the generated card header.
// Phase draft 65d6dd294a55: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Verdigris
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&destroy(target()))])
    .card();
