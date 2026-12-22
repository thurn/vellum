// Generated from the card store by `just card header`: notes go below the end marker.
//! Rain of Thorns {4}{G}{G}
//! Sorcery
//!
//! Choose one or more —
//! • Destroy target artifact.
//! • Destroy target enchantment.
//! • Destroy target land.
// End of the generated card header.
// Phase draft e445d6d885c5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RainOfThorns
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::range(1, 3),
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
                    Filter::Types(Types::ENCHANTMENT),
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
