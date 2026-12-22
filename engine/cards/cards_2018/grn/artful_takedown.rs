// Generated from the card store by `just card header`: notes go below the end marker.
//! Artful Takedown {2}{U}{B}
//! Instant
//!
//! Choose one or both —
//! • Tap target creature.
//! • Target creature gets -2/-4 until end of turn.
// End of the generated card header.
// Phase draft 70ad3e152e2d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArtfulTakedown
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::range(1, 2),
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(&Effect::Tap(target()), &[TargetSpec::creature()]),
            Mode::new(
                &modify(
                    target(),
                    &[Modification::ModifyPt(-2, -4)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
        ],
        spree: false,
    })])
    .card();
