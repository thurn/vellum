// Generated from the card store by `just card header`: notes go below the end marker.
//! Isolation at Orthanc {3}{U}
//! Instant
//!
//! Put target creature into its owner's library second from the top.
// End of the generated card header.
// Provisional (unread df7f0e2811f3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IsolationAtOrthanc
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&put_into_library(target(), LibraryPosition::FromTop(2)))])
    .card();
