// Generated from the card store by `just card header`: notes go below the end marker.
//! Glimpse the Sun God {X}{W}
//! Instant
//!
//! Tap X target creatures. Scry 1. (Look at the top card of your library. You may put that card on
//! the bottom.)
// End of the generated card header.
// Phase draft 6ff4720cf85d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlimpseTheSunGod
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[Effect::Tap(target()), scry(you(), 1)]))])
    .card();
