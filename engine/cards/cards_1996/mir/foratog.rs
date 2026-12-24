// Generated from the card store by `just card header`: notes go below the end marker.
//! Foratog {2}{G}
//! Creature — Atog, 1/2
//!
//! {G}, Sacrifice a Forest: This creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 78cdec64695f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Foratog
    .abilities(&[Ability::activated(Cost::of(
        mana("{G}"),
        &[CostPart::sacrifice(Filter::Subtype(Subtype::Forest))],
    ))
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
