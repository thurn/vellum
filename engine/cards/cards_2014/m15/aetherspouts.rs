// Generated from the card store by `just card header`: notes go below the end marker.
//! Aetherspouts {3}{U}{U}
//! Instant
//!
//! For each attacking creature, its owner puts it on their choice of the top or bottom of their
//! library.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Aetherspouts
    .abilities(&[Ability::spell().effect(&put_into_library(
        permanents(Filter::Attacking),
        LibraryPosition::TopOrBottom,
    ))])
    .card();
