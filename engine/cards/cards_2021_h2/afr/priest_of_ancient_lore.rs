// Generated from the card store by `just card header`: notes go below the end marker.
//! Priest of Ancient Lore {2}{W}
//! Creature — Dwarf Cleric, 2/1
//!
//! When this creature enters, you gain 1 life and draw a card.
// End of the generated card header.
// Provisional (unread b331774b919f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PriestOfAncientLore
    .abilities(&[when_enters(&sequence(&[
        gain_life(you(), 1),
        draw(you(), 1),
    ]))])
    .card();
