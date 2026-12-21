// Generated from the card store by `just card header`: notes go below the end marker.
//! Whisk Away {2}{U}
//! Instant
//!
//! Put target attacking or blocking creature on top of its owner's library.
// End of the generated card header.
// Phase draft e9da9e3304d5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhiskAway
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
