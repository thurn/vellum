// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel of Renewal {5}{W}
//! Creature — Angel Ally, 4/4
//!
//! Flying
//! When this creature enters, you gain 1 life for each creature you control.
// End of the generated card header.
// Phase draft f7162b3ae292: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelOfRenewal
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&Effect::GainLife {
        player: you(),
        amount: Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
    })])
    .card();
