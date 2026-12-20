// Generated from the card store by `just card header`: notes go below the end marker.
//! Natural Obsolescence {1}{G}
//! Instant
//!
//! Put target artifact on the bottom of its owner's library.
// End of the generated card header.
// Phase draft 547468c36ed5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NaturalObsolescence
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Bottom))])
    .card();
