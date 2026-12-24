// Generated from the card store by `just card header`: notes go below the end marker.
//! Iroh, Firebending Instructor {2}{R}
//! Legendary Creature — Human Noble Ally, 2/2
//!
//! Whenever Iroh attacks, attacking creatures get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread d17b89299d9a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IrohFirebendingInstructor
    .abilities(&[whenever_attacks(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ])),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
