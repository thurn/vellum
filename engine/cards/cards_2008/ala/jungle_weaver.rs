// Generated from the card store by `just card header`: notes go below the end marker.
//! Jungle Weaver {5}{G}{G}
//! Creature — Spider, 5/6
//!
//! Reach (This creature can block creatures with flying.)
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 1512623cceda: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JungleWeaver
    .keywords(Keywords::REACH)
    .abilities(&[Ability::cycling(mana("{2}"))])
    .card();
