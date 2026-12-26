// Generated from the card store by `just card header`: notes go below the end marker.
//! Orc General {2}{R}
//! Creature — Orc Warrior, 2/2
//!
//! {T}, Sacrifice another Orc or Goblin: Other Orc creatures get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread ef98664e7c12, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrcGeneral
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice_another(Filter::AnyOf(&[
            Filter::Subtype(Subtype::Orc),
            Filter::Subtype(Subtype::Goblin),
        ])),
    ]))
    .effect(&modify(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Orc),
        ]))),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
