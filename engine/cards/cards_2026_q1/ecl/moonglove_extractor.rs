// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonglove Extractor {2}{B}
//! Creature — Elf Warlock, 2/1
//!
//! Whenever this creature attacks, you draw a card and lose 1 life.
// End of the generated card header.
// Provisional (unread 64b2652d6833, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoongloveExtractor
    .abilities(&[whenever_attacks(&sequence(&[
        draw(you(), 1),
        lose_life(you(), 1),
    ]))])
    .card();
