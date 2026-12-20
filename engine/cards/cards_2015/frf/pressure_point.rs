// Generated from the card store by `just card header`: notes go below the end marker.
//! Pressure Point {1}{W}
//! Instant
//!
//! Tap target creature.
//! Draw a card.
// End of the generated card header.
// Phase draft 3206719cdf8d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PressurePoint
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[Effect::Tap(target()), draw(you(), 1)]))])
    .card();
