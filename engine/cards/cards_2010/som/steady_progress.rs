// Generated from the card store by `just card header`: notes go below the end marker.
//! Steady Progress {2}{U}
//! Instant
//!
//! Proliferate. (Choose any number of permanents and/or players, then give each another counter of
//! each kind already there.)
//! Draw a card.
// End of the generated card header.
// Phase draft 6099b7c92804: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteadyProgress
    .abilities(&[Ability::spell().effect(&sequence(&[Effect::Proliferate, draw(you(), 1)]))])
    .card();
