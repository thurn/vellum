// Generated from the card store by `just card header`: notes go below the end marker.
//! Forced March {X}{B}{B}{B}
//! Sorcery
//!
//! Destroy all creatures with mana value X or less.
// End of the generated card header.
// Phase draft 75174ed3b870: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForcedMarch
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        mana_value_at_most_x(),
    ]))))])
    .card();
