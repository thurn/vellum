// Generated from the card store by `just card header`: notes go below the end marker.
//! Dori, Bearer of Friends {2}{R}
//! Legendary Creature — Dwarf Warrior, 3/2
//!
//! Trample
//! When Dori enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token:
//! Add one mana of any color.")
// End of the generated card header.
// Provisional (unread 7e41f2e8c834, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::DoriBearerOfFriends
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&create_tokens(you(), &TREASURE, 1))])
    .card()
    .creating(&[&TREASURE]);
