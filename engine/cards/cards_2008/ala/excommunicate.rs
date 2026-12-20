// Generated from the card store by `just card header`: notes go below the end marker.
//! Excommunicate {2}{W}
//! Sorcery
//!
//! Put target creature on top of its owner's library.
// End of the generated card header.
// Phase draft b6bb6a810e47: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Excommunicate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
