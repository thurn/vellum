// Generated from the card store by `just card header`: notes go below the end marker.
//! Glare of Heresy {1}{W}
//! Sorcery
//!
//! Exile target white permanent.
// End of the generated card header.
// Phase draft 3ac99607071c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlareOfHeresy
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Colors(Colors::WHITE),
        ))
        .effect(&exile(target()))])
    .card();
