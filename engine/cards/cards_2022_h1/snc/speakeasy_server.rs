// Generated from the card store by `just card header`: notes go below the end marker.
//! Speakeasy Server {4}{W}
//! Creature — Bird Citizen, 3/3
//!
//! Flying
//! When this creature enters, you gain 1 life for each other creature you control.
// End of the generated card header.
// Phase draft cb55a36e93ff: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpeakeasyServer
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&Effect::GainLife {
        player: you(),
        amount: Amount::Count(&Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])))),
    })])
    .card();
