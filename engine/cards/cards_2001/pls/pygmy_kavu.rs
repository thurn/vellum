// Generated from the card store by `just card header`: notes go below the end marker.
//! Pygmy Kavu {3}{G}
//! Creature — Kavu, 1/2
//!
//! When this creature enters, draw a card for each black creature your opponents control.
// End of the generated card header.
// Provisional (unread acdc5debc4c1, rulings, ui): `just set debt` says what is left to settle.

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
