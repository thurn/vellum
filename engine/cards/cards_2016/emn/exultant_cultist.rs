// Generated from the card store by `just card header`: notes go below the end marker.
//! Exultant Cultist {2}{U}
//! Creature — Human Wizard, 2/2
//!
//! When this creature dies, draw a card.
// End of the generated card header.
// Phase draft f5dd2cae156f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExultantCultist
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])
    .card();
