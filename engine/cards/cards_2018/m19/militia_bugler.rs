// Generated from the card store by `just card header`: notes go below the end marker.
//! Militia Bugler {2}{W}
//! Creature — Human Soldier, 2/3
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! When this creature enters, look at the top four cards of your library. You may reveal a creature
//! card with power 2 or less from among them and put it into your hand. Put the rest on the bottom
//! of your library in a random order.
// End of the generated card header.
// Provisional (unread 13cb25b70b2b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MilitiaBugler
    .keywords(Keywords::VIGILANCE)
    .abilities(&[when_enters(&dig(
        you(),
        4,
        Taken::Choose(&may_reveal_into_hand(Filter::All(&[
            Filter::Types(Types::CREATURE),
            power_at_most(2),
        ]))),
        LibraryOrder::Random,
    ))])
    .card();
