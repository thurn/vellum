// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Soothsayer {R}
//! Creature — Goblin Shaman, 1/1
//!
//! {R}, {T}, Sacrifice a Goblin: Red creatures get +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 5ff691cc732c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinSoothsayer
    .abilities(&[Ability::activated(Cost::of(
        mana("{R}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Subtype(Subtype::Goblin)),
        ],
    ))
    .effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::RED),
        ])),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
