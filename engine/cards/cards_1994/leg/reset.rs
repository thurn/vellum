// Generated from the card store by `just card header`: notes go below the end marker.
//! Reset {U}{U}
//! Instant
//!
//! Cast this spell only during an opponent's turn after their upkeep step.
//! Untap all lands you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Reset
    .cast_only_if(&Condition::During {
        turn: Some(Players::EachOpponent),
        point: TurnPoint::AfterStep(TurnStep::Upkeep),
    })
    .abilities(&[
        Ability::spell().effect(&Effect::Untap(permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ])))),
    ])
    .card();
