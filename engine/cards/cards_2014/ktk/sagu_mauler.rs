// Generated from the card store by `just card header`: notes go below the end marker.
//! Sagu Mauler {4}{G}{U}
//! Creature — Beast, 6/6
//!
//! Trample, hexproof
//! Morph {3}{G}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread 6491b2941810, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaguMauler
    .keywords(Keywords::HEXPROOF.union(Keywords::TRAMPLE))
    .casting(&[CastingOption::Morph(Cost::mana(mana("{3}{G}{U}")))])
    .card();
