// Generated from the card store by `just card header`: notes go below the end marker.
//! Ritual of Soot {2}{B}{B}
//! Sorcery
//!
//! Destroy all creatures with mana value 3 or less.
// End of the generated card header.
// Provisional (unread 32a978d43514, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RitualOfSoot
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        mana_value_at_most(3),
    ]))))])
    .card();
