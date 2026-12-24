// Generated from the card store by `just card header`: notes go below the end marker.
//! True Love's Kiss {2}{W}{W}
//! Instant
//!
//! Exile target artifact or enchantment.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 7c65bc517b63, rulings, ui): `just set debt` says what is left to settle.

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
