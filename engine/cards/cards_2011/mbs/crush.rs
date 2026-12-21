// Generated from the card store by `just card header`: notes go below the end marker.
//! Crush {R}
//! Instant
//!
//! Destroy target noncreature artifact.
// End of the generated card header.
// Phase draft 310daedad4f2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Crush
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Not(&Filter::Types(Types::CREATURE)),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
