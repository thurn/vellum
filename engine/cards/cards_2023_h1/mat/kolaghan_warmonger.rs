// Generated from the card store by `just card header`: notes go below the end marker.
//! Kolaghan Warmonger {2}{R}
//! Creature — Ogre Warrior, 3/2
//!
//! Haste
//! Whenever this creature attacks, look at the top six cards of your library. You may reveal a
//! Dragon card from among them and put it into your hand. Put the rest on the bottom of your
//! library in a random order.
// End of the generated card header.
// Provisional (unread 5e529ba5d3c0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KolaghanWarmonger
    .keywords(Keywords::HASTE)
    .abilities(&[whenever_attacks(&dig(
        you(),
        6,
        Taken::Choose(&may_reveal_into_hand(Filter::Subtype(Subtype::Dragon))),
        LibraryOrder::Random,
    ))])
    .card();
