// Generated from the card store by `just card header`: notes go below the end marker.
//! Flame-Kin Zealot {1}{R}{R}{W}
//! Creature — Elemental Berserker, 2/2
//!
//! When this creature enters, creatures you control get +1/+1 and gain haste until end of turn.
// End of the generated card header.
// Provisional (unread 6649a46be9e5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlameKinZealot
    .abilities(&[when_enters(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::HASTE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
