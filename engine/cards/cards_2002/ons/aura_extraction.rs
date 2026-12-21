// Generated from the card store by `just card header`: notes go below the end marker.
//! Aura Extraction {1}{W}
//! Instant
//!
//! Put target enchantment on top of its owner's library.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft cea9bfbea0a9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuraExtraction
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ENCHANTMENT),
            ))
            .effect(&put_into_library(target(), LibraryPosition::Top)),
        Ability::cycling(mana("{2}")),
    ])
    .card();
