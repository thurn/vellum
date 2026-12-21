// Generated from the card store by `just card header`: notes go below the end marker.
//! True Love's Kiss {2}{W}{W}
//! Instant
//!
//! Exile target artifact or enchantment.
//! Draw a card.
// End of the generated card header.
// Phase draft 7c65bc517b63: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrueLovesKiss
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&sequence(&[exile(target()), draw(you(), 1)]))])
    .card();
