// Generated from the card store by `just card header`: notes go below the end marker.
//! Forced Landing {1}{G}
//! Instant
//!
//! Put target creature with flying on the bottom of its owner's library.
// End of the generated card header.
// Phase draft 8b92ff10e221: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForcedLanding
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Bottom))])
    .card();
