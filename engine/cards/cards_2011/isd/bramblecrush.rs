// Generated from the card store by `just card header`: notes go below the end marker.
//! Bramblecrush {2}{G}{G}
//! Sorcery
//!
//! Destroy target noncreature permanent.
// End of the generated card header.
// Phase draft 4f35aa071b18: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Bramblecrush
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::CREATURE)),
        ))
        .effect(&destroy(target()))])
    .card();
