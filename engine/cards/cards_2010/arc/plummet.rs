// Generated from the card store by `just card header`: notes go below the end marker.
//! Plummet {1}{G}
//! Instant
//!
//! Destroy target creature with flying.
// End of the generated card header.
// Phase draft 6d7cedde0e62: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Plummet
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
