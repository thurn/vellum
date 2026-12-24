// Generated from the card store by `just card header`: notes go below the end marker.
//! Jokulhaups {4}{R}{R}
//! Sorcery
//!
//! Destroy all artifacts, creatures, and lands. They can't be regenerated.
// End of the generated card header.
// Provisional (unread b2e1c26a9856, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Jokulhaups
    .abilities(&[
        Ability::spell().effect(&destroy_without_regeneration(permanents(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::LAND),
        ])))),
    ])
    .card();
