// Generated from the card store by `just card header`: notes go below the end marker.
//! Searchlight Companion {3}
//! Artifact Creature — Drone, 1/1
//!
//! Flying
//! When this creature enters, create a 1/1 colorless Spirit creature token.
// End of the generated card header.
// Provisional (unread bbba09a0b71f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Searchlight Companion
static SPIRIT: CardDef = Token::SpiritTokenC11.card();

pub static CARD: CardDef = Printed::SearchlightCompanion
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&create_tokens(you(), &SPIRIT, 1))])
    .card()
    .creating(&[&SPIRIT]);
