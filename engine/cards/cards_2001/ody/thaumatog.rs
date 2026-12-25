// Generated from the card store by `just card header`: notes go below the end marker.
//! Thaumatog {1}{G}{W}
//! Creature — Atog, 1/2
//!
//! Sacrifice a land: This creature gets +1/+1 until end of turn.
//! Sacrifice an enchantment: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 7458cc4dcfef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Thaumatog
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::LAND,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::ENCHANTMENT,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
