// Generated from the card store by `just card header`: notes go below the end marker.
//! Riptide Crab {1}{W}{U}
//! Creature — Crab, 1/3
//!
//! Vigilance
//! When this creature dies, draw a card.
// End of the generated card header.
// Phase draft e1722b3bbe1d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiptideCrab
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])
    .card();
