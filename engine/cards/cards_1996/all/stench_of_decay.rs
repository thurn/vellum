// Generated from the card store by `just card header`: notes go below the end marker.
//! Stench of Decay {1}{B}{B}
//! Instant
//!
//! Nonartifact creatures get -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 6558ae0df3bb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StenchOfDecay
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Types(Types::ARTIFACT)),
        ])),
        &[Modification::ModifyPt(-1, -1)],
        Duration::EndOfTurn,
    ))])
    .card();
