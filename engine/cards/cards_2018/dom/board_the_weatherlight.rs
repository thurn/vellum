// Generated from the card store by `just card header`: notes go below the end marker.
//! Board the Weatherlight {1}{W}
//! Sorcery
//!
//! Look at the top five cards of your library. You may reveal a historic card from among them and
//! put it into your hand. Put the rest on the bottom of your library in a random order. (Artifacts,
//! legendaries, and Sagas are historic.)
// End of the generated card header.
// Provisional (unread 52698319359a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoardTheWeatherlight
    .abilities(&[Ability::spell().effect(&dig(
        you(),
        5,
        Taken::Choose(&may_reveal_into_hand(Filter::Historic)),
        LibraryOrder::Random,
    ))])
    .card();
