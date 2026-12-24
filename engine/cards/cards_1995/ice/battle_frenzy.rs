// Generated from the card store by `just card header`: notes go below the end marker.
//! Battle Frenzy {2}{R}
//! Instant
//!
//! Green creatures you control get +1/+1 until end of turn.
//! Nongreen creatures you control get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 96364d9e71ae, rulings, ui): `just set debt` says what is left to settle.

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
