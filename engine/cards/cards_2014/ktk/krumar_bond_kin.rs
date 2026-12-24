// Generated from the card store by `just card header`: notes go below the end marker.
//! Krumar Bond-Kin {3}{B}{B}
//! Creature — Orc Warrior, 5/3
//!
//! Morph {4}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread 46242b15b12c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrumarBondKin
    .casting(&[CastingOption::Morph(Cost::mana(mana("{4}{B}")))])
    .card();
