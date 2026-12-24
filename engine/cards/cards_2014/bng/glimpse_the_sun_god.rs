// Generated from the card store by `just card header`: notes go below the end marker.
//! Glimpse the Sun God {X}{W}
//! Instant
//!
//! Tap X target creatures. Scry 1. (Look at the top card of your library. You may put that card on
//! the bottom.)
// End of the generated card header.
// Provisional (unread 6ff4720cf85d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlimpseTheSunGod
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[Effect::Tap(target()), scry(you(), 1)]))])
    .card();
