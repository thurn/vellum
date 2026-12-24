// Generated from the card store by `just card header`: notes go below the end marker.
//! Hoodwink {1}{U}
//! Instant
//!
//! Return target artifact, enchantment, or land to its owner's hand.
// End of the generated card header.
// Provisional (unread c98be0af47ee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hoodwink
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
                Filter::Types(Types::LAND),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
