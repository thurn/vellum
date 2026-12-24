// Generated from the card store by `just card header`: notes go below the end marker.
//! Witness of the Ages {6}
//! Artifact Creature — Golem, 4/4
//!
//! Morph {5} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time
//! for its morph cost.)
// End of the generated card header.
// Provisional (unread 927e2bc657a5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitnessOfTheAges
    .casting(&[CastingOption::Morph(Cost::mana(mana("{5}")))])
    .card();
