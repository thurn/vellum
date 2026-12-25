// Generated from the card store by `just card header`: notes go below the end marker.
//! Unlucky Drop {3}{U}
//! Instant
//!
//! Target artifact or creature's owner puts it on their choice of the top or bottom of their
//! library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnluckyDrop
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(
            Types::ARTIFACT.union(Types::CREATURE),
        )))
        .effect(&put_into_library(target(), LibraryPosition::TopOrBottom))])
    .card();
