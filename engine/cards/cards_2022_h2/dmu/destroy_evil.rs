// Generated from the card store by `just card header`: notes go below the end marker.
//! Destroy Evil {1}{W}
//! Instant
//!
//! Choose one —
//! • Destroy target creature with toughness 4 or greater.
//! • Destroy target enchantment.
// End of the generated card header.
// Phase draft b5df7bbf11ef: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DestroyEvil
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), toughness_at_least(4)]),
                )],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ENCHANTMENT),
                )],
            ),
        ],
        spree: false,
    })])
    .card();
