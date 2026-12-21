// Generated from the card store by `just card header`: notes go below the end marker.
//! Dromar's Charm {W}{U}{B}
//! Instant
//!
//! Choose one —
//! • You gain 5 life.
//! • Counter target spell.
//! • Target creature gets -2/-2 until end of turn.
// End of the generated card header.
// Phase draft df41d8fbe139: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DromarsCharm
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(&gain_life(you(), 5), &[]),
            Mode::new(&counter(target()), &[TargetSpec::spell()]),
            Mode::new(
                &modify(
                    target(),
                    &[Modification::ModifyPt(-2, -2)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
        ],
        spree: false,
    })])
    .card();
