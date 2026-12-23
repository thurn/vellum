// Generated from the card store by `just card header`: notes go below the end marker.
//! Wandering Mind {1}{U}{R}
//! Creature — Horror, 2/1
//!
//! Flying
//! When this creature enters, look at the top six cards of your library. You may reveal a
//! noncreature, nonland card from among them and put it into your hand. Put the rest on the bottom
//! of your library in a random order.
// End of the generated card header.
// Phase draft 079d2d7c2b25: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WanderingMind
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&dig(
        you(),
        6,
        Taken::Choose(&may_reveal_into_hand(Filter::All(&[
            Filter::Not(&Filter::Types(Types::CREATURE)),
            Filter::Not(&Filter::Types(Types::LAND)),
        ]))),
        LibraryOrder::Random,
    ))])
    .card();
