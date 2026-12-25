// Generated from the card store by `just card header`: notes go below the end marker.
//! Thoughtweft Gambit {4}{W/U}{W/U}
//! Instant
//!
//! Tap all creatures your opponents control and untap all creatures you control.
// End of the generated card header.
// Provisional (unread bc3aaeb8ad8e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThoughtweftGambit
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Tap(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ]))),
        Effect::Untap(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
