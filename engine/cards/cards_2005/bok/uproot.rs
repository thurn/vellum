// Generated from the card store by `just card header`: notes go below the end marker.
//! Uproot {3}{G}
//! Sorcery — Arcane
//!
//! Put target land on top of its owner's library.
// End of the generated card header.
// Phase draft 3b82c0bba4e1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Uproot
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
