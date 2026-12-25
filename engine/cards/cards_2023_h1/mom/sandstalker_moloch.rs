// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandstalker Moloch {1}{G}{G}
//! Creature — Lizard, 4/2
//!
//! Flash
//! When this creature enters, if an opponent cast a blue and/or black spell this turn, look at the
//! top four cards of your library. You may reveal a permanent card from among them and put it into
//! your hand. Put the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SandstalkerMoloch
    .keywords(Keywords::FLASH)
    .abilities(&[when_enters(&dig(
        you(),
        4,
        Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::PERMANENT))),
        LibraryOrder::Random,
    ))
    .only_if(&Condition::CastSpellOfColor(
        Players::EachOpponent,
        Colors::BLUE.union(Colors::BLACK),
    ))])
    .card();
