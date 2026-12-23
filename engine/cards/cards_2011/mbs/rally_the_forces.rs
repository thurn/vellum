// Generated from the card store by `just card header`: notes go below the end marker.
//! Rally the Forces {2}{R}
//! Instant
//!
//! Attacking creatures get +1/+0 and gain first strike until end of turn.
// End of the generated card header.
// Phase draft d8f39622c185: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
