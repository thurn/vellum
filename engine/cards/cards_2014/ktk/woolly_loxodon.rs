// Generated from the card store by `just card header`: notes go below the end marker.
//! Woolly Loxodon {5}{G}{G}
//! Creature — Elephant Warrior, 6/7
//!
//! Morph {5}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread 8beca8252fa6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WoollyLoxodon
    .casting(&[CastingOption::Morph(Cost::mana(mana("{5}{G}")))])
    .card();
