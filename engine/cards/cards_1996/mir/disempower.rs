// Generated from the card store by `just card header`: notes go below the end marker.
//! Disempower {1}{W}
//! Instant
//!
//! Put target artifact or enchantment on top of its owner's library.
// End of the generated card header.
// Phase draft 6affe4bc2f17: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
