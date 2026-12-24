// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardians' Pledge {1}{W}{W}
//! Instant
//!
//! White creatures you control get +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 7cac312a39a5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuardiansPledge
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Colors(Colors::WHITE),
        ])),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
