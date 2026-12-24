// Generated from the card store by `just card header`: notes go below the end marker.
//! Nature's Ruin {2}{B}
//! Sorcery
//!
//! Destroy all green creatures.
// End of the generated card header.
// Provisional (unread 18a611f44328, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NaturesRuin
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Colors(Colors::GREEN),
    ]))))])
    .card();
