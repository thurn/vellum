// Generated from the card store by `just card header`: notes go below the end marker.
//! Deface {R}
//! Sorcery
//!
//! Choose one —
//! • Destroy target artifact.
//! • Destroy target creature with defender.
// End of the generated card header.
// Phase draft ece1b624908a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Deface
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
                    Filter::Types(Types::ARTIFACT),
                )],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Keywords(Keywords::DEFENDER),
                    ]),
                )],
            ),
        ],
        spree: false,
    })])
    .card();
