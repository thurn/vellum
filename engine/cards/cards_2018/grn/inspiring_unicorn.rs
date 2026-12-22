// Generated from the card store by `just card header`: notes go below the end marker.
//! Inspiring Unicorn {2}{W}{W}
//! Creature — Unicorn, 2/2
//!
//! Whenever this creature attacks, creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 522f27bbce76: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InspiringUnicorn
    .abilities(&[whenever_attacks(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
