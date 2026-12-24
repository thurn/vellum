// Generated from the card store by `just card header`: notes go below the end marker.
//! Metal Fatigue {2}{W}
//! Instant
//!
//! Tap all artifacts.
// End of the generated card header.
// Provisional (unread 78e13817b41c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MetalFatigue
    .abilities(&[Ability::spell().effect(&Effect::Tap(permanents(Filter::Types(Types::ARTIFACT))))])
    .card();
