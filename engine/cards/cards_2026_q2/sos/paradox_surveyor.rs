// Generated from the card store by `just card header`: notes go below the end marker.
//! Paradox Surveyor {G}{G/U}{U}
//! Creature — Elf Druid, 3/3
//!
//! Reach
//! When this creature enters, look at the top five cards of your library. You may reveal a land
//! card or a card with {X} in its mana cost from among them and put it into your hand. Put the rest
//! on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LAND_OR_X: Choose = may_reveal_into_hand(Filter::AnyOf(&[
    Filter::Types(Types::LAND),
    Filter::ManaCostHasX,
]));

pub static CARD: CardDef = Printed::ParadoxSurveyor
    .keywords(Keywords::REACH)
    .abilities(&[when_enters(&dig(
        you(),
        5,
        Taken::Choose(&LAND_OR_X),
        LibraryOrder::Random,
    ))])
    .card();
