// Generated from the card store by `just card header`: notes go below the end marker.
//! Dori, Bearer of Friends {2}{R}
//! Legendary Creature — Dwarf Warrior, 3/2
//!
//! Trample
//! When Dori enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token:
//! Add one mana of any color.")
// End of the generated card header.
// Phase draft 7e41f2e8c834: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::DoriBearerOfFriends
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&create_tokens(you(), &TREASURE, 1))])
    .card()
    .creating(&[&TREASURE]);
