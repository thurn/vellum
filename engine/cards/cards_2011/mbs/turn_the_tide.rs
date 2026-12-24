// Generated from the card store by `just card header`: notes go below the end marker.
//! Turn the Tide {1}{U}
//! Instant
//!
//! Creatures your opponents control get -2/-0 until end of turn.
// End of the generated card header.
// Provisional (unread 18a9e722db24, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TurnTheTide
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ])),
        &[Modification::ModifyPt(-2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
