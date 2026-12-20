// Generated from the card store by `just card header`: notes go below the end marker.
//! Feral Prowler {1}{G}
//! Creature — Cat, 1/3
//!
//! When this creature dies, draw a card.
// End of the generated card header.
// Phase draft 7dc61a457ea5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeralProwler
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])
    .card();
