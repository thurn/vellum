// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin General {1}{R}{R}
//! Creature — Goblin Warrior, 1/1
//!
//! Whenever this creature attacks, Goblin creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 904adc02b7e8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinGeneral
    .abilities(&[whenever_attacks(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Goblin),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
