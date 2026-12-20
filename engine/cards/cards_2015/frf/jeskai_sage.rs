// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeskai Sage {1}{U}
//! Creature — Human Monk, 1/1
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! When this creature dies, draw a card.
// End of the generated card header.
// Phase draft 5b2e9b2e53cf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JeskaiSage
    .abilities(&[
        Ability::prowess(),
        Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1)),
    ])
    .card();
