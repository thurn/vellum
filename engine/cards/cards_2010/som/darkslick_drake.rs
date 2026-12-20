// Generated from the card store by `just card header`: notes go below the end marker.
//! Darkslick Drake {2}{U}{U}
//! Creature — Phyrexian Drake, 2/4
//!
//! Flying
//! When this creature dies, draw a card.
// End of the generated card header.
// Phase draft 06e003f70757: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkslickDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])
    .card();
