// Generated from the card store by `just card header`: notes go below the end marker.
//! Extinguish {1}{U}
//! Instant
//!
//! Counter target sorcery spell.
// End of the generated card header.
// Phase draft 64f7840460fa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Extinguish
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::SORCERY),
        ))
        .effect(&counter(target()))])
    .card();
