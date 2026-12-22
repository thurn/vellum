// Generated from the card store by `just card header`: notes go below the end marker.
//! Fierce Witchstalker {2}{G}{G}
//! Creature — Wolf, 4/4
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! When this creature enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this
//! token: You gain 3 life.")
// End of the generated card header.
// Phase draft ca9a05810cce: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::FierceWitchstalker
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&create_tokens(you(), &FOOD, 1))])
    .card()
    .creating(&[&FOOD]);
