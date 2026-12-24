// Generated from the card store by `just card header`: notes go below the end marker.
//! Glacial Stalker {5}{U}
//! Creature — Elemental, 4/5
//!
//! Morph {4}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread 4ea42d9868fd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlacialStalker
    .casting(&[CastingOption::Morph(Cost::mana(mana("{4}{U}")))])
    .card();
