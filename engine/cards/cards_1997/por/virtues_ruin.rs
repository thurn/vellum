// Generated from the card store by `just card header`: notes go below the end marker.
//! Virtue's Ruin {2}{B}
//! Sorcery
//!
//! Destroy all white creatures.
// End of the generated card header.
// Provisional (unread fe6342d4b326, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VirtuesRuin
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Colors(Colors::WHITE),
    ]))))])
    .card();
