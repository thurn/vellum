// Generated from the card store by `just card header`: notes go below the end marker.
//! Thalakos Mistfolk {2}{U}
//! Creature — Thalakos Illusion, 2/1
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! {U}: Put this creature on top of its owner's library.
// End of the generated card header.
// Phase draft bfc6d7bb7d0c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThalakosMistfolk
    .keywords(Keywords::SHADOW)
    .abilities(&[Ability::activated(Cost::mana(mana("{U}")))
        .effect(&put_into_library(this(), LibraryPosition::Top))])
    .card();
