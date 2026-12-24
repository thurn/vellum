// Generated from the card store by `just card header`: notes go below the end marker.
//! Clickslither {1}{R}{R}{R}
//! Creature — Insect, 3/3
//!
//! Haste
//! Sacrifice a Goblin: This creature gets +2/+2 and gains trample until end of turn.
// End of the generated card header.
// Provisional (unread ffe2965182d9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Clickslither
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Goblin,
        ))]))
        .effect(&modify(
            this(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
