// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardians' Pledge {1}{W}{W}
//! Instant
//!
//! White creatures you control get +2/+2 until end of turn.
// End of the generated card header.
// Phase draft 7cac312a39a5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
