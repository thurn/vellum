// Generated from the card store by `just card header`: notes go below the end marker.
//! Whip-Spine Drake {3}{U}{U}
//! Creature — Drake, 3/3
//!
//! Flying
//! Morph {2}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread f828a1f4f296, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhipSpineDrake
    .keywords(Keywords::FLYING)
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{W}")))])
    .card();
