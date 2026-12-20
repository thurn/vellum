// Generated from the card store by `just card header`: notes go below the end marker.
//! Spitting Gourna {3}{G}{G}
//! Creature — Beast, 3/4
//!
//! Reach (This creature can block creatures with flying.)
//! Morph {4}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Phase draft 0e316996e70d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpittingGourna
    .keywords(Keywords::REACH)
    .casting(&[CastingOption::Morph(Cost::mana(mana("{4}{G}")))])
    .card();
