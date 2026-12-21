// Generated from the card store by `just card header`: notes go below the end marker.
//! Searchlight Companion {3}
//! Artifact Creature — Drone, 1/1
//!
//! Flying
//! When this creature enters, create a 1/1 colorless Spirit creature token.
// End of the generated card header.
// Phase draft bbba09a0b71f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Searchlight Companion
static SPIRIT: CardDef = Token::SpiritTokenC11.card();

pub static CARD: CardDef = Printed::SearchlightCompanion
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&create_tokens(you(), &SPIRIT, 1))])
    .card()
    .creating(&[&SPIRIT]);
