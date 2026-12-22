// Generated from the card store by `just card header`: notes go below the end marker.
//! Final Revels {4}{B}
//! Sorcery
//!
//! Choose one —
//! • All creatures get +2/+0 until end of turn.
//! • All creatures get -0/-2 until end of turn.
// End of the generated card header.
// Phase draft 20505653a324: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FinalRevels
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &modify(
                    permanents(Filter::Types(Types::CREATURE)),
                    &[Modification::ModifyPt(2, 0)],
                    Duration::EndOfTurn,
                ),
                &[],
            ),
            Mode::new(
                &modify(
                    permanents(Filter::Types(Types::CREATURE)),
                    &[Modification::ModifyPt(0, -2)],
                    Duration::EndOfTurn,
                ),
                &[],
            ),
        ],
        spree: false,
    })])
    .card();
