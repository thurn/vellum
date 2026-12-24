// Generated from the card store by `just card header`: notes go below the end marker.
//! Righteous Charge {1}{W}{W}
//! Sorcery
//!
//! Creatures you control get +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 018485a1a07e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RighteousCharge
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
