// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Gagglemaster {3}{W}{W}
//! Creature — Bird Warrior, 4/3
//!
//! Flying
//! When this creature enters, you gain 2 life for each creature you control with flying.
// End of the generated card header.
// Phase draft 5737f0bba98c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenGagglemaster
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&Effect::GainLife {
        player: you(),
        amount: Amount::Times(
            2,
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Keywords(Keywords::FLYING),
            ]))),
        ),
    })])
    .card();
