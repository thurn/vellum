// Generated from the card store by `just card header`: notes go below the end marker.
//! Pygmy Kavu {3}{G}
//! Creature — Kavu, 1/2
//!
//! When this creature enters, draw a card for each black creature your opponents control.
// End of the generated card header.
// Phase draft acdc5debc4c1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PygmyKavu
    .abilities(&[when_enters(&Effect::Draw {
        player: you(),
        count: Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
            Filter::Colors(Colors::BLACK),
        ]))),
    })])
    .card();
