// Generated from the card store by `just card header`: notes go below the end marker.
//! Fallow Earth {2}{G}
//! Sorcery
//!
//! Put target land on top of its owner's library.
// End of the generated card header.
// Provisional (unread 976d023df01e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FallowEarth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
