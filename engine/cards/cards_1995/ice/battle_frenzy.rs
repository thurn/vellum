// Generated from the card store by `just card header`: notes go below the end marker.
//! Battle Frenzy {2}{R}
//! Instant
//!
//! Green creatures you control get +1/+1 until end of turn.
//! Nongreen creatures you control get +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 96364d9e71ae: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattleFrenzy
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::GREEN),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Not(&Filter::Colors(Colors::GREEN)),
            ])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
