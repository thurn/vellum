// Generated from the card store by `just card header`: notes go below the end marker.
//! Time Ebb {2}{U}
//! Sorcery
//!
//! Put target creature on top of its owner's library.
// End of the generated card header.
// Provisional (unread d29cd0882aa4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimeEbb
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
