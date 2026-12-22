// Generated from the card store by `just card header`: notes go below the end marker.
//! Wandering Musicians {3}{R/W}
//! Creature — Human Bard Ally, 2/5
//!
//! Whenever this creature attacks, creatures you control get +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 0eda60343485: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WanderingMusicians
    .abilities(&[whenever_attacks(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
