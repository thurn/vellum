// Generated from the card store by `just card header`: notes go below the end marker.
//! Cast Down {1}{B}
//! Instant
//!
//! Destroy target nonlegendary creature.
// End of the generated card header.
// Phase draft c215dc08317a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CastDown
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
