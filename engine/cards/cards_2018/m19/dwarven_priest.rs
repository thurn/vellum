// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Priest {3}{W}
//! Creature — Dwarf Cleric, 2/4
//!
//! When this creature enters, you gain 1 life for each creature you control.
// End of the generated card header.
// Phase draft 14427482456d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarvenPriest
    .abilities(&[when_enters(&Effect::GainLife {
        player: you(),
        amount: Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
    })])
    .card();
