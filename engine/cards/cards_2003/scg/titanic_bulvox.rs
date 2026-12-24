// Generated from the card store by `just card header`: notes go below the end marker.
//! Titanic Bulvox {6}{G}{G}
//! Creature — Beast, 7/4
//!
//! Trample
//! Morph {4}{G}{G}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its morph cost.)
// End of the generated card header.
// Provisional (unread 381a65124fdf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TitanicBulvox
    .keywords(Keywords::TRAMPLE)
    .casting(&[CastingOption::Morph(Cost::mana(mana("{4}{G}{G}{G}")))])
    .card();
