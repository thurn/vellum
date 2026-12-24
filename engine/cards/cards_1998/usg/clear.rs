// Generated from the card store by `just card header`: notes go below the end marker.
//! Clear {1}{W}
//! Instant
//!
//! Destroy target enchantment.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread c8b707b25e33, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Clear
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ENCHANTMENT),
            ))
            .effect(&destroy(target())),
        Ability::cycling(mana("{2}")),
    ])
    .card();
