// Generated from the card store by `just card header`: notes go below the end marker.
//! Outlaw Medic {1}{W}
//! Creature — Human Rogue, 1/3
//!
//! Lifelink
//! When this creature dies, draw a card.
// End of the generated card header.
// Phase draft ebf789f8ff1f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OutlawMedic
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])
    .card();
