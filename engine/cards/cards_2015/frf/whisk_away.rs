// Generated from the card store by `just card header`: notes go below the end marker.
//! Whisk Away {2}{U}
//! Instant
//!
//! Put target attacking or blocking creature on top of its owner's library.
// End of the generated card header.
// Provisional (unread e9da9e3304d5, rulings, ui): `just set debt` says what is left to settle.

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
