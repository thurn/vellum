// Generated from the card store by `just card header`: notes go below the end marker.
//! Undersea Invader {4}{U}{U}
//! Creature — Giant Rogue, 5/6
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! This creature enters tapped.
// End of the generated card header.
// Phase draft 231ae5172199: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnderseaInvader
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();
