// Generated from the card store by `just card header`: notes go below the end marker.
//! Volcanic Rush {4}{R}
//! Instant
//!
//! Attacking creatures get +2/+0 and gain trample until end of turn.
// End of the generated card header.
// Phase draft d57c8b38d3db: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
