// Generated from the card store by `just card header`: notes go below the end marker.
//! Elementalist Adept {1}{U}
//! Creature — Human Wizard, 2/1
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Phase draft 3c9f50e4e45f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElementalistAdept
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::prowess()])
    .card();
