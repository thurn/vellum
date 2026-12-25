// Generated from the card store by `just card header`: notes go below the end marker.
//! Sumala Woodshaper {2}{G}{W}
//! Creature — Elf Druid, 2/1
//!
//! When this creature enters, look at the top four cards of your library. You may reveal a creature
//! or enchantment card from among them and put it into your hand. Put the rest on the bottom of
//! your library in a random order.
// End of the generated card header.
// Provisional (unread 665b604547b1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SumalaWoodshaper
    .abilities(&[when_enters(&dig(
        you(),
        4,
        Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ENCHANTMENT),
        ]))),
        LibraryOrder::Random,
    ))])
    .card();
