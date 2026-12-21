// Generated from the card store by `just card header`: notes go below the end marker.
//! Witness of the Ages {6}
//! Artifact Creature — Golem, 4/4
//!
//! Morph {5} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time
//! for its morph cost.)
// End of the generated card header.
// Phase draft 927e2bc657a5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitnessOfTheAges
    .casting(&[CastingOption::Morph(Cost::mana(mana("{5}")))])
    .card();
