// Generated from the card store by `just card header`: notes go below the end marker.
//! Umezawa's Charm {1}{B}
//! Instant
//!
//! Choose one —
//! • Target creature gets +2/+2 until end of turn.
//! • Target creature gets -1/-1 until end of turn.
//! • You gain 2 life.
// End of the generated card header.
// Phase draft 440ed7c7a198: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UmezawasCharm
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &modify(
                    target(),
                    &[Modification::ModifyPt(2, 2)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &modify(
                    target(),
                    &[Modification::ModifyPt(-1, -1)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
            Mode::new(&gain_life(you(), 2), &[]),
        ],
        spree: false,
    })])
    .card();
