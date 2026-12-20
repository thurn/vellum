// Generated from the card store by `just card header`: notes go below the end marker.
//! Regal Force {4}{G}{G}{G}
//! Creature — Elemental, 5/5
//!
//! When this creature enters, draw a card for each green creature you control.
// End of the generated card header.
// Phase draft b122b8982d0c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RegalForce
    .abilities(&[when_enters(&Effect::Draw {
        player: you(),
        count: Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Colors(Colors::GREEN),
        ]))),
    })])
    .card();
