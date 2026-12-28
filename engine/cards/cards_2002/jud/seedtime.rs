// Generated from the card store by `just card header`: notes go below the end marker.
//! Seedtime {1}{G}
//! Instant
//!
//! Cast this spell only during your turn.
//! Take an extra turn after this one if an opponent cast a blue spell this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Seedtime
    .cast_only_if(&Condition::TurnOf(Players::You))
    .abilities(&[Ability::spell().effect(&if_then(
        Condition::CastSpellOfColor(Players::EachOpponent, Colors::BLUE),
        &extra_turn(you()),
    ))])
    .card();
