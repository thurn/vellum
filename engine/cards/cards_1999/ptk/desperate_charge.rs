// Generated from the card store by `just card header`: notes go below the end marker.
//! Desperate Charge {2}{B}
//! Sorcery
//!
//! Creatures you control get +2/+0 until end of turn.
// End of the generated card header.
// Phase draft 9748f6565b82: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesperateCharge
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
