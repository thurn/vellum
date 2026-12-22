// Generated from the card store by `just card header`: notes go below the end marker.
//! Grixis Charm {U}{B}{R}
//! Instant
//!
//! Choose one —
//! • Return target permanent to its owner's hand.
//! • Target creature gets -4/-4 until end of turn.
//! • Creatures you control get +2/+0 until end of turn.
// End of the generated card header.
// Phase draft 8400c0818bf1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrixisCharm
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
                &modify(
                    target(),
                    &[Modification::ModifyPt(-4, -4)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &modify(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    &[Modification::ModifyPt(2, 0)],
                    Duration::EndOfTurn,
                ),
                &[],
            ),
        ],
        spree: false,
    })])
    .card();
