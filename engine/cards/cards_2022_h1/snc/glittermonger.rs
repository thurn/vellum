// Generated from the card store by `just card header`: notes go below the end marker.
//! Glittermonger {3}{G}
//! Creature — Elf Rogue, 1/4
//!
//! {T}: Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of
//! any color.")
// End of the generated card header.
// Phase draft 720844795584: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::Glittermonger
    .abilities(&[Ability::activated(Cost::TAP).effect(&create_tokens(you(), &TREASURE, 1))])
    .card()
    .creating(&[&TREASURE]);
