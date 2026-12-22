// Generated from the card store by `just card header`: notes go below the end marker.
//! Victory's Herald {3}{W}{W}{W}
//! Creature — Angel, 4/4
//!
//! Flying
//! Whenever this creature attacks, attacking creatures gain flying and lifelink until end of turn.
// End of the generated card header.
// Phase draft 62679d3918da: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VictorysHerald
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ])),
        &[Modification::AddKeywords(
            Keywords::FLYING.union(Keywords::LIFELINK),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
