// Generated from the card store by `just card header`: notes go below the end marker.
//! Eternal Isolation {1}{W}
//! Sorcery
//!
//! Put target creature with power 4 or greater on the bottom of its owner's library.
// End of the generated card header.
// Provisional (unread 7e87a19fba18, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EternalIsolation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Bottom))])
    .card();
