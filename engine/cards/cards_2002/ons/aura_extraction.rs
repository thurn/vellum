// Generated from the card store by `just card header`: notes go below the end marker.
//! Aura Extraction {1}{W}
//! Instant
//!
//! Put target enchantment on top of its owner's library.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread cea9bfbea0a9, rulings, ui): `just set debt` says what is left to settle.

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
