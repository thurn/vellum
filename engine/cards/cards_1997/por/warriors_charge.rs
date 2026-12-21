// Generated from the card store by `just card header`: notes go below the end marker.
//! Warrior's Charge {2}{W}
//! Sorcery
//!
//! Creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 44a8ffb27f85: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarriorsCharge
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
