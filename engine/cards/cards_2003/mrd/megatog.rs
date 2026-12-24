// Generated from the card store by `just card header`: notes go below the end marker.
//! Megatog {4}{R}{R}
//! Creature — Atog, 3/4
//!
//! Sacrifice an artifact: This creature gets +3/+3 and gains trample until end of turn.
// End of the generated card header.
// Provisional (unread 94ba9b08d995, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Megatog
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::ARTIFACT,
        ))]))
        .effect(&modify(
            this(),
            &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
