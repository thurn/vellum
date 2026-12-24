// Generated from the card store by `just card header`: notes go below the end marker.
//! Griptide {3}{U}
//! Instant
//!
//! Put target creature on top of its owner's library.
// End of the generated card header.
// Provisional (unread d757b4a8183f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Griptide
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
