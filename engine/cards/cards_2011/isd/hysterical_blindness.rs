// Generated from the card store by `just card header`: notes go below the end marker.
//! Hysterical Blindness {2}{U}
//! Instant
//!
//! Creatures your opponents control get -4/-0 until end of turn.
// End of the generated card header.
// Provisional (unread 332c3ddc76ad, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HystericalBlindness
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ])),
        &[Modification::ModifyPt(-4, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
