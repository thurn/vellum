// Generated from the card store by `just card header`: notes go below the end marker.
//! Glorious Charge {1}{W}
//! Instant
//!
//! Creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 202aec666b12, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GloriousCharge
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
