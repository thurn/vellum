// Generated from the card store by `just card header`: notes go below the end marker.
//! Maelstrom Colossus {8}
//! Artifact Creature — Golem, 7/7
//!
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards
//! on the bottom in a random order.)
// End of the generated card header.
// Phase draft a324cdb005f2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaelstromColossus
    .abilities(&[Ability::cascade()])
    .card();
