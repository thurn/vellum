// Generated from the card store by `just card header`: notes go below the end marker.
//! Inspiring Unicorn {2}{W}{W}
//! Creature — Unicorn, 2/2
//!
//! Whenever this creature attacks, creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 522f27bbce76, rulings, ui): `just set debt` says what is left to settle.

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
