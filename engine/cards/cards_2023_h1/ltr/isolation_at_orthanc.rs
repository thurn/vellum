// Generated from the card store by `just card header`: notes go below the end marker.
//! Isolation at Orthanc {3}{U}
//! Instant
//!
//! Put target creature into its owner's library second from the top.
// End of the generated card header.
// Phase draft df7f0e2811f3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IsolationAtOrthanc
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&put_into_library(target(), LibraryPosition::FromTop(2)))])
    .card();
