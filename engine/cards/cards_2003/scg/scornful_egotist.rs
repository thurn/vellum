// Generated from the card store by `just card header`: notes go below the end marker.
//! Scornful Egotist {7}{U}
//! Creature — Human Wizard, 1/1
//!
//! Morph {U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time
//! for its morph cost.)
// End of the generated card header.
// Provisional (unread 4351f7b24bde, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScornfulEgotist
    .casting(&[CastingOption::Morph(Cost::mana(mana("{U}")))])
    .card();
