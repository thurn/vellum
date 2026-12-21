// Generated from the card store by `just card header`: notes go below the end marker.
//! Youthful Scholar {3}{U}
//! Creature — Human Wizard, 2/2
//!
//! When this creature dies, draw two cards.
// End of the generated card header.
// Phase draft dfc53f3abe16: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YouthfulScholar
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 2))])
    .card();
