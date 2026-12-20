// Generated from the card store by `just card header`: notes go below the end marker.
//! Extinguish All Hope {4}{B}{B}
//! Sorcery
//!
//! Destroy all nonenchantment creatures.
// End of the generated card header.
// Phase draft 6503cbe1ecd1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExtinguishAllHope
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Types(Types::ENCHANTMENT)),
    ]))))])
    .card();
