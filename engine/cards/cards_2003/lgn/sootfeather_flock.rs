// Generated from the card store by `just card header`: notes go below the end marker.
//! Sootfeather Flock {4}{B}
//! Creature — Bird, 3/2
//!
//! Flying
//! Morph {3}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread fcdd2ab25c44, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SootfeatherFlock
    .keywords(Keywords::FLYING)
    .casting(&[CastingOption::Morph(Cost::mana(mana("{3}{B}")))])
    .card();
