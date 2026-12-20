// Generated from the card store by `just card header`: notes go below the end marker.
//! Temporal Spring {1}{G}{U}
//! Sorcery
//!
//! Put target permanent on top of its owner's library.
// End of the generated card header.
// Phase draft 0ba35f7df04f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemporalSpring
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
