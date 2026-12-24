// Generated from the card store by `just card header`: notes go below the end marker.
//! Path of Anger's Flame {2}{R}
//! Instant — Arcane
//!
//! Creatures you control get +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 854ec5174194, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PathOfAngersFlame
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
