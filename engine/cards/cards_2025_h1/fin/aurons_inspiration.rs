// Generated from the card store by `just card header`: notes go below the end marker.
//! Auron's Inspiration {2}{W}
//! Instant
//!
//! Attacking creatures get +2/+0 until end of turn.
//! Flashback {2}{W}{W} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Phase draft 7f4149474fb0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
