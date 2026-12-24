// Generated from the card store by `just card header`: notes go below the end marker.
//! Blinding Light {2}{W}
//! Sorcery
//!
//! Tap all nonwhite creatures.
// End of the generated card header.
// Provisional (unread f7a636025b03, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlindingLight
    .abilities(&[
        Ability::spell().effect(&Effect::Tap(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Colors(Colors::WHITE)),
        ])))),
    ])
    .card();
