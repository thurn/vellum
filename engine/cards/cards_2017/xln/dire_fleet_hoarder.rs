// Generated from the card store by `just card header`: notes go below the end marker.
//! Dire Fleet Hoarder {1}{B}
//! Creature — Human Pirate, 2/1
//!
//! When this creature dies, create a Treasure token. (It's an artifact with "{T}, Sacrifice this
//! token: Add one mana of any color.")
// End of the generated card header.
// Phase draft 2273e7fd28e5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::DireFleetHoarder
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &TREASURE, 1))])
    .card()
    .creating(&[&TREASURE]);
