// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Lookout {1}{R}
//! Creature — Goblin, 1/2
//!
//! {T}, Sacrifice a Goblin: Goblin creatures get +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 714d1c3afaed, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinLookout
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::Subtype(Subtype::Goblin)),
    ]))
    .effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Goblin),
        ])),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
