// Generated from the card store by `just card header`: notes go below the end marker.
//! Volatile Claws {2}{R}
//! Instant
//!
//! Until end of turn, creatures you control get +2/+0 and gain all creature types.
// End of the generated card header.
// Provisional (unread 668d52e5f449, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolatileClaws
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[
            Modification::ModifyPt(2, 0),
            Modification::AddEveryCreatureType,
        ],
        Duration::EndOfTurn,
    ))])
    .card();
