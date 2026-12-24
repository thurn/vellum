// Generated from the card store by `just card header`: notes go below the end marker.
//! Flamekin Gildweaver {3}{R}
//! Creature — Elemental Sorcerer, 4/3
//!
//! Trample
//! When this creature enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this
//! token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread 50a0e9b309be, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::FlamekinGildweaver
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&create_tokens(you(), &TREASURE, 1))])
    .card()
    .creating(&[&TREASURE]);
