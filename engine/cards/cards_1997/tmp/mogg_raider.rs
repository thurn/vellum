// Generated from the card store by `just card header`: notes go below the end marker.
//! Mogg Raider {R}
//! Creature — Goblin, 1/1
//!
//! Sacrifice a Goblin: Target creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread c3fa3ca1cb57, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoggRaider
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Goblin,
        ))]))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
