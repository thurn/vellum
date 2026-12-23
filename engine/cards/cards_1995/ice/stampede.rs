// Generated from the card store by `just card header`: notes go below the end marker.
//! Stampede {1}{G}{G}
//! Instant
//!
//! Attacking creatures get +1/+0 and gain trample until end of turn.
// End of the generated card header.
// Phase draft 73814aa1c974: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Stampede
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ])),
        &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
