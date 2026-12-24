// Generated from the card store by `just card header`: notes go below the end marker.
//! Forced Retreat {2}{U}
//! Sorcery
//!
//! Put target creature on top of its owner's library.
// End of the generated card header.
// Provisional (unread d9c3e301bbbf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForcedRetreat
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
