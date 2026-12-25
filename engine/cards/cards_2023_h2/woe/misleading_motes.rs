// Generated from the card store by `just card header`: notes go below the end marker.
//! Misleading Motes {3}{U}
//! Instant
//!
//! Target creature's owner puts it on their choice of the top or bottom of their library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MisleadingMotes
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&put_into_library(target(), LibraryPosition::TopOrBottom))])
    .card();
