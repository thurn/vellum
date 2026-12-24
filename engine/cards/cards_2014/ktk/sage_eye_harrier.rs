// Generated from the card store by `just card header`: notes go below the end marker.
//! Sage-Eye Harrier {4}{W}
//! Creature — Bird Warrior, 1/5
//!
//! Flying
//! Morph {3}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread 8bfee24eaf5d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SageEyeHarrier
    .keywords(Keywords::FLYING)
    .casting(&[CastingOption::Morph(Cost::mana(mana("{3}{W}")))])
    .card();
