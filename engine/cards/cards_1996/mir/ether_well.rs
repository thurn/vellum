// Generated from the card store by `just card header`: notes go below the end marker.
//! Ether Well {3}{U}
//! Instant
//!
//! Put target creature on top of its owner's library. If that creature is red, you may put it on
//! the bottom of its owner's library instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TOP: Effect = put_into_library(target(), LibraryPosition::Top);

pub static CARD: CardDef = Printed::EtherWell
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Is(target(), Filter::Colors(Colors::RED)),
            &one_of(&[TOP, put_into_library(target(), LibraryPosition::Bottom)]),
            &TOP,
        ))])
    .card();
