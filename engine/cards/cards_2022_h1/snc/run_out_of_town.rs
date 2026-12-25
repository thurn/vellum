// Generated from the card store by `just card header`: notes go below the end marker.
//! Run Out of Town {3}{U}
//! Instant
//!
//! The owner of target nonland permanent puts it on their choice of the top or bottom of their
//! library.
// End of the generated card header.
// Provisional (unread 7961cb22da78, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RunOutOfTown
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&put_into_library(target(), LibraryPosition::TopOrBottom))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
