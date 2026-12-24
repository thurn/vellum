// Generated from the card store by `just card header`: notes go below the end marker.
//! Auron's Inspiration {2}{W}
//! Instant
//!
//! Attacking creatures get +2/+0 until end of turn.
//! Flashback {2}{W}{W} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (unread 7f4149474fb0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuronsInspiration
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ])),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{2}{W}{W}"),
        parts: &[],
    }])
    .card();
