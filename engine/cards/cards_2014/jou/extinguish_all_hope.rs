// Generated from the card store by `just card header`: notes go below the end marker.
//! Extinguish All Hope {4}{B}{B}
//! Sorcery
//!
//! Destroy all nonenchantment creatures.
// End of the generated card header.
// Provisional (unread 6503cbe1ecd1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExtinguishAllHope
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Types(Types::ENCHANTMENT)),
    ]))))])
    .card();
