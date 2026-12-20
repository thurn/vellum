// Generated from the card store by `just card header`: notes go below the end marker.
//! Romantic Rendezvous {1}{R}
//! Sorcery
//!
//! Discard a card, then draw two cards.
// End of the generated card header.
// Phase draft a0e704064f93: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RomanticRendezvous
    .abilities(&[Ability::spell().effect(&sequence(&[discard(you(), 1), draw(you(), 2)]))])
    .card();
