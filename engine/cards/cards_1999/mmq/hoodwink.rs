// Generated from the card store by `just card header`: notes go below the end marker.
//! Hoodwink {1}{U}
//! Instant
//!
//! Return target artifact, enchantment, or land to its owner's hand.
// End of the generated card header.
// Phase draft c98be0af47ee: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
