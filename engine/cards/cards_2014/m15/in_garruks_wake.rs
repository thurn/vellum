// Generated from the card store by `just card header`: notes go below the end marker.
//! In Garruk's Wake {7}{B}{B}
//! Sorcery
//!
//! Destroy all creatures you don't control and all planeswalkers you don't control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InGarruksWake
    .abilities(&[Ability::spell().effect(&destroy(Objects::And(
        &permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Whose(&Players::You)),
        ])),
        &permanents(Filter::All(&[
            Filter::Types(Types::PLANESWALKER),
            Filter::Not(&Filter::Whose(&Players::You)),
        ])),
    )))])
    .card();
