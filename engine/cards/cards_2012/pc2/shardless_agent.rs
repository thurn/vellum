// Generated from the card store by `just card header`: notes go below the end marker.
//! Shardless Agent {1}{G}{U}
//! Artifact Creature — Human Rogue, 2/2
//!
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards
//! on the bottom in a random order.)
// End of the generated card header.
// Phase draft e472b4dc5c9b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShardlessAgent
    .abilities(&[Ability::cascade()])
    .card();
