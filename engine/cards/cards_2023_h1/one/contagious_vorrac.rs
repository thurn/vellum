// Generated from the card store by `just card header`: notes go below the end marker.
//! Contagious Vorrac {2}{G}
//! Creature — Phyrexian Boar Beast, 3/3
//!
//! When this creature enters, look at the top four cards of your library. You may reveal a land
//! card from among them and put it into your hand. Put the rest on the bottom of your library in a
//! random order. If you didn't put a card into your hand this way, proliferate. (Choose any number
//! of permanents and/or players, then give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ContagiousVorrac
    .abilities(&[when_enters(&sequence(&[
        dig(
            you(),
            4,
            Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::LAND))),
            LibraryOrder::Random,
        ),
        if_then(Condition::Not(&Condition::Did), &Effect::Proliferate),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
