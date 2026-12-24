// Generated from the card store by `just card header`: notes go below the end marker.
//! Thalakos Mistfolk {2}{U}
//! Creature — Thalakos Illusion, 2/1
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! {U}: Put this creature on top of its owner's library.
// End of the generated card header.
// Provisional (unread bfc6d7bb7d0c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThalakosMistfolk
    .keywords(Keywords::SHADOW)
    .abilities(&[Ability::activated(Cost::mana(mana("{U}")))
        .effect(&put_into_library(this(), LibraryPosition::Top))])
    .card();
