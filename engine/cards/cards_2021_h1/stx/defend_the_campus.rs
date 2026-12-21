// Generated from the card store by `just card header`: notes go below the end marker.
//! Defend the Campus {3}{W}
//! Instant
//!
//! Choose one —
//! • Creatures you control get +1/+1 until end of turn.
//! • Destroy target creature with power 4 or greater.
// End of the generated card header.
// Phase draft aabbc1cf8b32: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DefendTheCampus
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &modify(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    &[Modification::ModifyPt(1, 1)],
                    Duration::EndOfTurn,
                ),
                &[],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
                )],
            ),
        ],
        spree: false,
    })])
    .card();
