// Generated from the card store by `just card header`: notes go below the end marker.
//! Natural Obsolescence {1}{G}
//! Instant
//!
//! Put target artifact on the bottom of its owner's library.
// End of the generated card header.
// Provisional (unread 547468c36ed5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NaturalObsolescence
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Bottom))])
    .card();
