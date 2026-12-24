// Generated from the card store by `just card header`: notes go below the end marker.
//! Volcanic Rush {4}{R}
//! Instant
//!
//! Attacking creatures get +2/+0 and gain trample until end of turn.
// End of the generated card header.
// Provisional (unread d57c8b38d3db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolcanicRush
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ])),
        &[
            Modification::ModifyPt(2, 0),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
