// Generated from the card store by `just card header`: notes go below the end marker.
//! Thousand Winds {4}{U}{U}
//! Creature — Elemental, 5/6
//!
//! Flying
//! Morph {5}{U}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, return all other tapped creatures to their owners' hands.
// End of the generated card header.
// Provisional (unread 102694f9e950, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThousandWinds
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&return_to_hand(Objects::Other(
            &permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Tapped,
            ])),
        ))),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{5}{U}{U}")))])
    .card();
