// Generated from the card store by `just card header`: notes go below the end marker.
//! Totally Lost {4}{U}
//! Instant
//!
//! Put target nonland permanent on top of its owner's library.
// End of the generated card header.
// Provisional (unread 1854a01f0974, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TotallyLost
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
