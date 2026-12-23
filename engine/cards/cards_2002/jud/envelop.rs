// Generated from the card store by `just card header`: notes go below the end marker.
//! Envelop {U}
//! Instant
//!
//! Counter target sorcery spell.
// End of the generated card header.
// Phase draft 56f8354fd8be: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Envelop
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::SORCERY),
        ))
        .effect(&counter(target()))])
    .card();
