// Generated from the card store by `just card header`: notes go below the end marker.
//! Flash Flood {U}
//! Instant
//!
//! Choose one —
//! • Destroy target red permanent.
//! • Return target Mountain to its owner's hand.
// End of the generated card header.
// Phase draft e27149edc0b9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlashFlood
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
                    Filter::Colors(Colors::RED),
                )],
            ),
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Subtype(Subtype::Mountain),
                )],
            ),
        ],
        spree: false,
    })])
    .card();
