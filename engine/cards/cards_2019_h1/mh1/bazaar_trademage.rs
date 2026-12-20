// Generated from the card store by `just card header`: notes go below the end marker.
//! Bazaar Trademage {2}{U}
//! Creature — Human Wizard, 3/4
//!
//! Flying
//! When this creature enters, draw two cards, then discard three cards.
// End of the generated card header.
// Phase draft ecac11e35afc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BazaarTrademage
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[draw(you(), 2), discard(you(), 3)]))])
    .card();
