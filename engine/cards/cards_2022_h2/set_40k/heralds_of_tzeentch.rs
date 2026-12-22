// Generated from the card store by `just card header`: notes go below the end marker.
//! Heralds of Tzeentch {4}{U}
//! Creature — Demon, 3/3
//!
//! Flying
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards
//! on the bottom in a random order.)
// End of the generated card header.
// Phase draft 0e9c51439fc8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeraldsOfTzeentch
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::cascade()])
    .card();
