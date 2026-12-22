// Generated from the card store by `just card header`: notes go below the end marker.
//! Fangren Pathcutter {4}{G}{G}
//! Creature — Beast, 4/6
//!
//! Whenever this creature attacks, attacking creatures gain trample until end of turn.
// End of the generated card header.
// Phase draft 37c941a4ae9a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FangrenPathcutter
    .abilities(&[whenever_attacks(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ])),
        &[Modification::AddKeywords(Keywords::TRAMPLE)],
        Duration::EndOfTurn,
    ))])
    .card();
