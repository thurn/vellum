// Generated from the card store by `just card header`: notes go below the end marker.
//! Exiled Boggart {1}{B}
//! Creature — Goblin Rogue, 2/2
//!
//! When this creature dies, discard a card.
// End of the generated card header.
// Phase draft 603cd5a90b92: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExiledBoggart
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&discard(you(), 1))])
    .card();
