// Generated from the card store by `just card header`: notes go below the end marker.
//! Hysterical Blindness {2}{U}
//! Instant
//!
//! Creatures your opponents control get -4/-0 until end of turn.
// End of the generated card header.
// Phase draft 332c3ddc76ad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
