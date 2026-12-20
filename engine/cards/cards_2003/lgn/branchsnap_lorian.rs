// Generated from the card store by `just card header`: notes go below the end marker.
//! Branchsnap Lorian {1}{G}{G}
//! Creature — Beast, 4/1
//!
//! Trample
//! Morph {G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time
//! for its morph cost.)
// End of the generated card header.
// Phase draft 1338561a653d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BranchsnapLorian
    .keywords(Keywords::TRAMPLE)
    .casting(&[CastingOption::Morph(Cost::mana(mana("{G}")))])
    .card();
