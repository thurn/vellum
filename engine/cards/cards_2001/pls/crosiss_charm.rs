// Generated from the card store by `just card header`: notes go below the end marker.
//! Crosis's Charm {U}{B}{R}
//! Instant
//!
//! Choose one —
//! • Return target permanent to its owner's hand.
//! • Destroy target nonblack creature. It can't be regenerated.
//! • Destroy target artifact.
// End of the generated card header.
// Phase draft 19d07da38e18: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrosissCharm
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::one(TargetKind::Permanent, Filter::Any)],
            ),
            Mode::new(
                &destroy_without_regeneration(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Colors(Colors::BLACK)),
                    ]),
                )],
            ),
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
