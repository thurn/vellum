// Generated from the card store by `just card header`: notes go below the end marker.
//! Rally the Peasants {2}{W}
//! Instant
//!
//! Creatures you control get +2/+0 until end of turn.
//! Flashback {2}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread bafac51372b9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RallyThePeasants
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{2}{R}"),
        parts: &[],
    }])
    .card();
