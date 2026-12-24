// Generated from the card store by `just card header`: notes go below the end marker.
//! Rally the Forces {2}{R}
//! Instant
//!
//! Attacking creatures get +1/+0 and gain first strike until end of turn.
// End of the generated card header.
// Provisional (unread d8f39622c185, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RallyTheForces
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ])),
        &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::FIRST_STRIKE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
