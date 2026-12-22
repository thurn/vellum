// Generated from the card store by `just card header`: notes go below the end marker.
//! Start from Scratch {2}{R}
//! Sorcery — Lesson
//!
//! Choose one —
//! • Start from Scratch deals 1 damage to any target.
//! • Destroy target artifact.
// End of the generated card header.
// Phase draft 17d801e4f4a5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StartFromScratch
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(&deal_damage_to_any_target(1), &[TargetSpec::any_target()]),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT),
                )],
            ),
        ],
        spree: false,
    })])
    .card();
