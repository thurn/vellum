// Generated from the card store by `just card header`: notes go below the end marker.
//! Temporal Spring {1}{G}{U}
//! Sorcery
//!
//! Put target permanent on top of its owner's library.
// End of the generated card header.
// Provisional (unread 0ba35f7df04f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemporalSpring
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
