// Generated from the card store by `just card header`: notes go below the end marker.
//! Pianna, Nomad Captain {1}{W}{W}
//! Legendary Creature — Human Nomad, 2/2
//!
//! Whenever Pianna attacks, attacking creatures get +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 84bc624dacba: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PiannaNomadCaptain
    .abilities(&[whenever_attacks(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ])),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
