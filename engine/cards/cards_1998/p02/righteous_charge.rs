// Generated from the card store by `just card header`: notes go below the end marker.
//! Righteous Charge {1}{W}{W}
//! Sorcery
//!
//! Creatures you control get +2/+2 until end of turn.
// End of the generated card header.
// Phase draft 018485a1a07e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RighteousCharge
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
