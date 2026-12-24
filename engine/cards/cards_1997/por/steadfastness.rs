// Generated from the card store by `just card header`: notes go below the end marker.
//! Steadfastness {1}{W}
//! Sorcery
//!
//! Creatures you control get +0/+3 until end of turn.
// End of the generated card header.
// Provisional (unread abbd384e04c2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Steadfastness
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(0, 3)],
        Duration::EndOfTurn,
    ))])
    .card();
