// Generated from the card store by `just card header`: notes go below the end marker.
//! Temporal Eddy {2}{U}{U}
//! Sorcery
//!
//! Put target creature or land on top of its owner's library.
// End of the generated card header.
// Phase draft 3db32254a4f1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemporalEddy
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
