// Generated from the card store by `just card header`: notes go below the end marker.
//! Redcap Thief {2}{R}
//! Creature — Goblin Rogue, 2/3
//!
//! When this creature enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this
//! token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread 17ec3705874b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::RedcapThief
    .abilities(&[when_enters(&create_tokens(you(), &TREASURE, 1))])
    .card()
    .creating(&[&TREASURE]);
