// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashe, Princess of Dalmasca {2}{W}
//! Legendary Creature — Human Rebel Noble, 3/2
//!
//! Whenever Ashe attacks, look at the top five cards of your library. You may reveal an artifact
//! card from among them and put it into your hand. Put the rest on the bottom of your library in a
//! random order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshePrincessOfDalmasca
    .abilities(&[whenever_attacks(&dig(
        you(),
        5,
        Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::ARTIFACT))),
        LibraryOrder::Random,
    ))])
    .card();
