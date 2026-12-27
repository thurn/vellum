// Generated from the card store by `just card header`: notes go below the end marker.
//! Consign to Dream {2}{U}
//! Instant
//!
//! Return target permanent to its owner's hand. If that permanent is red or green, put it on top of
//! its owner's library instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConsignToDream
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Any))
        .effect(&if_else(
            Condition::Is(
                target(),
                Filter::AnyOf(&[Filter::Colors(Colors::RED), Filter::Colors(Colors::GREEN)]),
            ),
            &put_into_library(target(), LibraryPosition::Top),
            &return_to_hand(target()),
        ))])
    .card();
