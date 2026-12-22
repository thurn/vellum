// Generated from the card store by `just card header`: notes go below the end marker.
//! Glissa's Scorn {1}{G}
//! Instant
//!
//! Destroy target artifact. Its controller loses 1 life.
// End of the generated card header.
// Phase draft a037f0d3494d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlissasScorn
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&sequence(&[
            destroy(target()),
            lose_life(controller_of(target()), 1),
        ]))])
    .card();
