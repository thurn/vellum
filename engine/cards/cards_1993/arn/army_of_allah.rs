// Generated from the card store by `just card header`: notes go below the end marker.
//! Army of Allah {1}{W}{W}
//! Instant
//!
//! Attacking creatures get +2/+0 until end of turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmyOfAllah
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ])),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
