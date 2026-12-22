// Generated from the card store by `just card header`: notes go below the end marker.
//! Vandalize {4}{R}
//! Sorcery
//!
//! Choose one or both —
//! • Destroy target artifact.
//! • Destroy target land.
// End of the generated card header.
// Phase draft f949707b600e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vandalize
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::range(1, 2),
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT),
                )],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::LAND),
                )],
            ),
        ],
        spree: false,
    })])
    .card();
