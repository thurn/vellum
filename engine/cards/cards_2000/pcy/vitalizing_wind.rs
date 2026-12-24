// Generated from the card store by `just card header`: notes go below the end marker.
//! Vitalizing Wind {8}{G}
//! Instant
//!
//! Creatures you control get +7/+7 until end of turn.
// End of the generated card header.
// Provisional (unread 13e7134daa7b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VitalizingWind
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(7, 7)],
        Duration::EndOfTurn,
    ))])
    .card();
