// Generated from the card store by `just card header`: notes go below the end marker.
//! Blue Elemental Blast {U}
//! Instant
//!
//! Choose one —
//! • Counter target red spell.
//! • Destroy target red permanent.
// End of the generated card header.
// Phase draft 508275e233e5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlueElementalBlast
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &counter(target()),
                &[TargetSpec::one(
                    TargetKind::Spell,
                    Filter::Colors(Colors::RED),
                )],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Colors(Colors::RED),
                )],
            ),
        ],
        spree: false,
    })])
    .card();
