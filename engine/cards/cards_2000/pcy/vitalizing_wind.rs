// Generated from the card store by `just card header`: notes go below the end marker.
//! Vitalizing Wind {8}{G}
//! Instant
//!
//! Creatures you control get +7/+7 until end of turn.
// End of the generated card header.
// Phase draft 13e7134daa7b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VitalizingWind
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(7, 7)],
        Duration::EndOfTurn,
    ))])
    .card();
