// Generated from the card store by `just card header`: notes go below the end marker.
//! Spock, Always Your Friend {U}{R}
//! Legendary Creature — Vulcan Human Scientist, 2/2
//!
//! When Spock enters, look at the top four cards of your library. You may reveal a noncreature,
//! nonland card from among them and put it into your hand. Put the rest on the bottom of your
//! library in any order.
// End of the generated card header.
// Provisional (unread de83c2f70a46, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpockAlwaysYourFriend
    .abilities(&[when_enters(&dig(
        you(),
        4,
        Taken::Choose(&may_reveal_into_hand(Filter::All(&[
            Filter::Not(&Filter::Types(Types::CREATURE)),
            Filter::Not(&Filter::Types(Types::LAND)),
        ]))),
        LibraryOrder::Any,
    ))])
    .card();
