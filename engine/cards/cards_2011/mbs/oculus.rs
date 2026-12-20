// Generated from the card store by `just card header`: notes go below the end marker.
//! Oculus {1}{U}
//! Creature — Phyrexian Homunculus, 1/1
//!
//! When this creature dies, you may draw a card.
// End of the generated card header.
// Phase draft 2cf86d755b67: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Oculus
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&may(you(), &draw(you(), 1)))])
    .card();
