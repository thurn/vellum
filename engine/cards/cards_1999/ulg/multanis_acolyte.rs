// Generated from the card store by `just card header`: notes go below the end marker.
//! Multani's Acolyte {G}{G}
//! Creature — Elf, 2/1
//!
//! Echo {G}{G} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! When this creature enters, draw a card.
// End of the generated card header.
// Phase draft a4011db83436: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MultanisAcolyte
    .abilities(&[Ability::echo(mana("{G}{G}")), when_enters(&draw(you(), 1))])
    .card();
