// Generated from the card store by `just card header`: notes go below the end marker.
//! Trip Up {3}{U}
//! Instant
//!
//! Target nonland permanent's owner puts it on their choice of the top or bottom of their library.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TripUp
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::Not(&Filter::Types(
                Types::LAND,
            ))))
            .effect(&put_into_library(target(), LibraryPosition::TopOrBottom)),
        Ability::cycling(mana("{2}")),
    ])
    .card();
