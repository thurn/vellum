// Generated from the card store by `just card header`: notes go below the end marker.
//! Run Aground {3}{U}
//! Instant
//!
//! Put target artifact or creature on top of its owner's library.
// End of the generated card header.
// Phase draft 122e934d5f87: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RunAground
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
