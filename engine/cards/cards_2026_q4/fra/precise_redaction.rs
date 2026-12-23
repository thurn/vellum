// Generated from the card store by `just card header`: notes go below the end marker.
//! Precise Redaction {1}{U}
//! Instant
//!
//! Counter target white or black spell.
// End of the generated card header.
// Phase draft 306b93aa2cb1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PreciseRedaction
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::AnyOf(&[Filter::Colors(Colors::WHITE), Filter::Colors(Colors::BLACK)]),
        ))
        .effect(&counter(target()))])
    .card();
