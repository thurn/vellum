// Generated from the card store by `just card header`: notes go below the end marker.
//! Cleanse {2}{W}{W}
//! Sorcery
//!
//! Destroy all black creatures.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cleanse
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Colors(Colors::BLACK),
    ]))))])
    .card();
