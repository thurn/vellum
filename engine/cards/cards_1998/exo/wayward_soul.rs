// Generated from the card store by `just card header`: notes go below the end marker.
//! Wayward Soul {2}{U}{U}
//! Creature — Spirit, 3/2
//!
//! Flying
//! {U}: Put this creature on top of its owner's library.
// End of the generated card header.
// Phase draft e24b08e642c1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WaywardSoul
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{U}")))
        .effect(&put_into_library(this(), LibraryPosition::Top))])
    .card();
