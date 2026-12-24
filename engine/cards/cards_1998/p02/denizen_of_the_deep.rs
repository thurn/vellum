// Generated from the card store by `just card header`: notes go below the end marker.
//! Denizen of the Deep {6}{U}{U}
//! Creature — Serpent, 11/11
//!
//! When this creature enters, return each other creature you control to its owner's hand.
// End of the generated card header.
// Provisional (unread 419216acb981, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DenizenOfTheDeep
    .abilities(&[when_enters(&return_to_hand(Objects::Other(&permanents(
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    ))))])
    .card();
