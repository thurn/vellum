// Generated from the card store by `just card header`: notes go below the end marker.
//! Eagle of the Great Shelf {4}{W}
//! Creature — Bird Soldier, 2/5
//!
//! Flying
//! Whenever this creature attacks, it gets +1/+1 until end of turn for each other creature you
//! control.
// End of the generated card header.
// Provisional (unread 3f5cb6cf00ff, rulings, ui): `just set debt` says what is left to settle.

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
