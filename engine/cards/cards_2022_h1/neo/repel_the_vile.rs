// Generated from the card store by `just card header`: notes go below the end marker.
//! Repel the Vile {3}{W}
//! Instant
//!
//! Choose one —
//! • Exile target creature with power 4 or greater.
//! • Exile target enchantment.
// End of the generated card header.
// Phase draft 9bd8ac6edfea: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RepelTheVile
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &exile(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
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
