// Generated from the card store by `just card header`: notes go below the end marker.
//! Crush Contraband {3}{W}
//! Instant
//!
//! Choose one or both —
//! • Exile target artifact.
//! • Exile target enchantment.
// End of the generated card header.
// Phase draft c5b4da3865ce: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrushContraband
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::range(1, 2),
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &exile(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT),
                )],
            ),
            Mode::new(
                &exile(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ENCHANTMENT),
                )],
            ),
        ],
        spree: false,
    })])
    .card();
