// Generated from the card store by `just card header`: notes go below the end marker.
//! Temporal Eddy {2}{U}{U}
//! Sorcery
//!
//! Put target creature or land on top of its owner's library.
// End of the generated card header.
// Provisional (unread 3db32254a4f1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemporalEddy
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
