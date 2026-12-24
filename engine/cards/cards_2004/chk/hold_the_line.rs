// Generated from the card store by `just card header`: notes go below the end marker.
//! Hold the Line {1}{W}{W}
//! Instant
//!
//! Blocking creatures get +7/+7 until end of turn.
// End of the generated card header.
// Provisional (unread 2ed63ca81d48, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HoldTheLine
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Blocking,
        ])),
        &[Modification::ModifyPt(7, 7)],
        Duration::EndOfTurn,
    ))])
    .card();
