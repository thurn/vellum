// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloom Tender {1}{G}
//! Creature — Elf Druid, 1/1
//!
//! Vivid — {T}: For each color among permanents you control, add one mana of that color.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloomTender
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &Term::EACH_COLOR_AMONG_YOUR_PERMANENTS,
    )])
    .flavor_words(&[FlavorWord::new(0, "Vivid")])
    .card();
