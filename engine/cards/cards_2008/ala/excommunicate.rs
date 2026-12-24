// Generated from the card store by `just card header`: notes go below the end marker.
//! Excommunicate {2}{W}
//! Sorcery
//!
//! Put target creature on top of its owner's library.
// End of the generated card header.
// Provisional (unread b6bb6a810e47, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Excommunicate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
