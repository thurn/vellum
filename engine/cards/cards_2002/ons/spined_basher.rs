// Generated from the card store by `just card header`: notes go below the end marker.
//! Spined Basher {2}{B}
//! Creature — Zombie Beast, 3/1
//!
//! Morph {2}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread 7ffa4af6216a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpinedBasher
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{B}")))])
    .card();
