// Generated from the card store by `just card header`: notes go below the end marker.
//! Ethereal Guidance {2}{W}
//! Sorcery
//!
//! Creatures you control get +2/+1 until end of turn.
// End of the generated card header.
// Provisional (unread f6a849d0fa6b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EtherealGuidance
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(2, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
