// Generated from the card store by `just card header`: notes go below the end marker.
//! Wipe Clean {1}{W}
//! Instant
//!
//! Exile target enchantment.
//! Cycling {3} ({3}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread b1af40d964f8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WipeClean
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ENCHANTMENT),
            ))
            .effect(&exile(target())),
        Ability::cycling(mana("{3}")),
    ])
    .card();
