// Generated from the card store by `just card header`: notes go below the end marker.
//! Desperate Charge {2}{B}
//! Sorcery
//!
//! Creatures you control get +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 9748f6565b82, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesperateCharge
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
