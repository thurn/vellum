// Generated from the card store by `just card header`: notes go below the end marker.
//! Pressure Point {1}{W}
//! Instant
//!
//! Tap target creature.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 3206719cdf8d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PressurePoint
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[Effect::Tap(target()), draw(you(), 1)]))])
    .card();
