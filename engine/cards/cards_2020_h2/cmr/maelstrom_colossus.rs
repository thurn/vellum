// Generated from the card store by `just card header`: notes go below the end marker.
//! Maelstrom Colossus {8}
//! Artifact Creature — Golem, 7/7
//!
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards
//! on the bottom in a random order.)
// End of the generated card header.
// Provisional (unread a324cdb005f2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaelstromColossus
    .abilities(&[Ability::cascade()])
    .card();
