// Generated from the card store by `just card header`: notes go below the end marker.
//! Powerstone Engineer {1}{W}
//! Creature — Human Artificer, 2/1
//!
//! When this creature dies, create a tapped Powerstone token. (It's an artifact with "{T}: Add {C}.
//! This mana can't be spent to cast a nonartifact spell.")
// End of the generated card header.
// Phase draft 67a70067b297: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::PowerstoneEngineer
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&create_tapped_tokens(you(), &POWERSTONE, 1)),
    ])
    .card()
    .creating(&[&POWERSTONE]);
