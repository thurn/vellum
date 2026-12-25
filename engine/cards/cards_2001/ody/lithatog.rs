// Generated from the card store by `just card header`: notes go below the end marker.
//! Lithatog {1}{R}{G}
//! Creature — Atog, 1/2
//!
//! Sacrifice an artifact: This creature gets +1/+1 until end of turn.
//! Sacrifice a land: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 9152b6d68e6a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Lithatog
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::ARTIFACT,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::LAND,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
