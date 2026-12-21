// Generated from the card store by `just card header`: notes go below the end marker.
//! Buccaneer's Bravado {1}{R}
//! Instant
//!
//! Choose one —
//! • Target creature gets +1/+1 and gains first strike until end of turn.
//! • Target Pirate gets +1/+1 and gains double strike until end of turn.
// End of the generated card header.
// Phase draft b8f865b1adfb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BuccaneersBravado
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &modify(
                    target(),
                    &[
                        Modification::ModifyPt(1, 1),
                        Modification::AddKeywords(Keywords::FIRST_STRIKE),
                    ],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &modify(
                    target(),
                    &[
                        Modification::ModifyPt(1, 1),
                        Modification::AddKeywords(Keywords::DOUBLE_STRIKE),
                    ],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Subtype(Subtype::Pirate),
                )],
            ),
        ],
        spree: false,
    })])
    .card();
