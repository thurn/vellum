// Generated from the card store by `just card header`: notes go below the end marker.
//! Court Hussar {2}{U}
//! Creature — Vedalken Knight, 1/3
//!
//! Vigilance
//! When this creature enters, look at the top three cards of your library, then put one of them
//! into your hand and the rest on the bottom of your library in any order.
//! When this creature enters, sacrifice it unless {W} was spent to cast it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CourtHussar
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        when_enters(&dig(you(), 3, taken_into_hand(1), LibraryOrder::Any)),
        when_enters(&if_then(
            Condition::Not(&Condition::SpentMana(mana("{W}"))),
            &sacrifice(this()),
        )),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::It)])])
    .card();
