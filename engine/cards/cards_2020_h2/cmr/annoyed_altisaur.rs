// Generated from the card store by `just card header`: notes go below the end marker.
//! Annoyed Altisaur {5}{G}{G}
//! Creature — Dinosaur, 6/5
//!
//! Reach, trample
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards
//! on the bottom in a random order.)
// End of the generated card header.
// Phase draft 43972a6fda38: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnnoyedAltisaur
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[Ability::cascade()])
    .card();
