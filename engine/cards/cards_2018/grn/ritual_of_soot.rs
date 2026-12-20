// Generated from the card store by `just card header`: notes go below the end marker.
//! Ritual of Soot {2}{B}{B}
//! Sorcery
//!
//! Destroy all creatures with mana value 3 or less.
// End of the generated card header.
// Phase draft 32a978d43514: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RitualOfSoot
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        mana_value_at_most(3),
    ]))))])
    .card();
