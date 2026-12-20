// Generated from the card store by `just card header`: notes go below the end marker.
//! Priest of Ancient Lore {2}{W}
//! Creature — Dwarf Cleric, 2/1
//!
//! When this creature enters, you gain 1 life and draw a card.
// End of the generated card header.
// Phase draft b331774b919f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PriestOfAncientLore
    .abilities(&[when_enters(&sequence(&[
        gain_life(you(), 1),
        draw(you(), 1),
    ]))])
    .card();
