// Generated from the card store by `just card header`: notes go below the end marker.
//! Blink of an Eye {1}{U}
//! Instant
//!
//! Kicker {1}{U} (You may pay an additional {1}{U} as you cast this spell.)
//! Return target nonland permanent to its owner's hand. If this spell was kicked, draw a card.
// End of the generated card header.
// Phase draft df2cb875307c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlinkOfAnEye
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            if_then(Condition::Paid(CastingKind::Kicker), &draw(you(), 1)),
        ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{U}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
