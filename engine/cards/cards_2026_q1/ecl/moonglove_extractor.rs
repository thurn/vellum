// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonglove Extractor {2}{B}
//! Creature — Elf Warlock, 2/1
//!
//! Whenever this creature attacks, you draw a card and lose 1 life.
// End of the generated card header.
// Phase draft 64b2652d6833: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoongloveExtractor
    .abilities(&[whenever_attacks(&sequence(&[
        draw(you(), 1),
        lose_life(you(), 1),
    ]))])
    .card();
