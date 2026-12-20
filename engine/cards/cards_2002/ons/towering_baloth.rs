// Generated from the card store by `just card header`: notes go below the end marker.
//! Towering Baloth {6}{G}{G}
//! Creature — Beast, 7/6
//!
//! Morph {6}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Phase draft b10b3799e7da: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ToweringBaloth
    .casting(&[CastingOption::Morph(Cost::mana(mana("{6}{G}")))])
    .card();
