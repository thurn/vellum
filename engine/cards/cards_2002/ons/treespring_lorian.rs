// Generated from the card store by `just card header`: notes go below the end marker.
//! Treespring Lorian {5}{G}
//! Creature — Beast, 5/4
//!
//! Morph {5}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread 13a314ec9126, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreespringLorian
    .casting(&[CastingOption::Morph(Cost::mana(mana("{5}{G}")))])
    .card();
