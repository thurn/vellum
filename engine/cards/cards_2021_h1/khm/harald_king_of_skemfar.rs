// Generated from the card store by `just card header`: notes go below the end marker.
//! Harald, King of Skemfar {1}{B}{G}
//! Legendary Creature — Elf Warrior, 3/2
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When Harald enters, look at the top five cards of your library. You may reveal an Elf, Warrior,
//! or Tyvar card from among them and put it into your hand. Put the rest on the bottom of your
//! library in a random order.
// End of the generated card header.
// Provisional (unread ede239f41c5a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HaraldKingOfSkemfar
    .keywords(Keywords::MENACE)
    .abilities(&[when_enters(&dig(
        you(),
        5,
        Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
            Filter::Subtype(Subtype::Elf),
            Filter::Subtype(Subtype::Warrior),
            Filter::Subtype(Subtype::Tyvar),
        ]))),
        LibraryOrder::Random,
    ))])
    .card();
