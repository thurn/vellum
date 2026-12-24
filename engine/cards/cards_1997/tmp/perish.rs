// Generated from the card store by `just card header`: notes go below the end marker.
//! Perish {2}{B}
//! Sorcery
//!
//! Destroy all green creatures. They can't be regenerated.
// End of the generated card header.
// Provisional (unread 69a4166153dc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Perish
    .abilities(&[
        Ability::spell().effect(&destroy_without_regeneration(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::GREEN),
        ])))),
    ])
    .card();
