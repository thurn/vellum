// Generated from the card store by `just card header`: notes go below the end marker.
//! Disempower {1}{W}
//! Instant
//!
//! Put target artifact or enchantment on top of its owner's library.
// End of the generated card header.
// Provisional (unread 6affe4bc2f17, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Disempower
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
