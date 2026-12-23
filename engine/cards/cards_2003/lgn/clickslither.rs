// Generated from the card store by `just card header`: notes go below the end marker.
//! Clickslither {1}{R}{R}{R}
//! Creature — Insect, 3/3
//!
//! Haste
//! Sacrifice a Goblin: This creature gets +2/+2 and gains trample until end of turn.
// End of the generated card header.
// Phase draft ffe2965182d9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
