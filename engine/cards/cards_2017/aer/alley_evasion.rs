// Generated from the card store by `just card header`: notes go below the end marker.
//! Alley Evasion {W}
//! Instant
//!
//! Choose one —
//! • Target creature you control gets +1/+2 until end of turn.
//! • Return target creature you control to its owner's hand.
// End of the generated card header.
// Phase draft 1ec218f4da54: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlleyEvasion
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &modify(
                    target(),
                    &[Modification::ModifyPt(1, 2)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )],
            ),
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )],
            ),
        ],
        spree: false,
    })])
    .card();
