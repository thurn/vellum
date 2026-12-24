// Generated from the card store by `just card header`: notes go below the end marker.
//! Monastery Flock {2}{U}
//! Creature — Bird, 0/5
//!
//! Defender, flying
//! Morph {U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time
//! for its morph cost.)
// End of the generated card header.
// Provisional (unread 91fc5b40c3da, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MonasteryFlock
    .keywords(Keywords::DEFENDER.union(Keywords::FLYING))
    .casting(&[CastingOption::Morph(Cost::mana(mana("{U}")))])
    .card();
