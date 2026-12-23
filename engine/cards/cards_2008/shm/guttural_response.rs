// Generated from the card store by `just card header`: notes go below the end marker.
//! Guttural Response {R/G}
//! Instant
//!
//! Counter target blue instant spell.
// End of the generated card header.
// Phase draft 36e7d363b537: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GutturalResponse
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::All(&[Filter::Types(Types::INSTANT), Filter::Colors(Colors::BLUE)]),
        ))
        .effect(&counter(target()))])
    .card();
