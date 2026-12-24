// Generated from the card store by `just card header`: notes go below the end marker.
//! Plunge into Winter {1}{W}
//! Instant
//!
//! Tap up to one target creature. Scry 1, then draw a card.
// End of the generated card header.
// Provisional (unread c19c03addd6a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlungeIntoWinter
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            scry(you(), 1),
            draw(you(), 1),
        ]))])
    .card();
