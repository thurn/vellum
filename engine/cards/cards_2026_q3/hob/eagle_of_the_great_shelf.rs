// Generated from the card store by `just card header`: notes go below the end marker.
//! Eagle of the Great Shelf {4}{W}
//! Creature — Bird Soldier, 2/5
//!
//! Flying
//! Whenever this creature attacks, it gets +1/+1 until end of turn for each other creature you
//! control.
// End of the generated card header.
// Phase draft 3f5cb6cf00ff: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EagleOfTheGreatShelf
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::plus_pt_by(
            &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])))),
            &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])))),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
