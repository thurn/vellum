// Generated from the card store by `just card header`: notes go below the end marker.
//! Spore Crawler {2}{G}
//! Creature — Fungus, 3/2
//!
//! When this creature dies, draw a card.
// End of the generated card header.
// Phase draft fdfcb6e266ac: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SporeCrawler
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])
    .card();
