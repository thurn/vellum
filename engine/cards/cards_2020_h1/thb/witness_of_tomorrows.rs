// Generated from the card store by `just card header`: notes go below the end marker.
//! Witness of Tomorrows {4}{U}
//! Enchantment Creature — Sphinx, 3/4
//!
//! Flying
//! {3}{U}: Scry 1.
// End of the generated card header.
// Phase draft 3580ea115e13: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitnessOfTomorrows
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{U}"))).effect(&scry(you(), 1))])
    .card();
