// Generated from the card store by `just card header`: notes go below the end marker.
//! Trumpet Blast {2}{R}
//! Instant
//!
//! Attacking creatures get +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread dea8c69813c2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrumpetBlast
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ])),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
