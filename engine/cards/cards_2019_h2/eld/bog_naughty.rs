// Generated from the card store by `just card header`: notes go below the end marker.
//! Bog Naughty {3}{B}{B}
//! Creature — Faerie, 3/3
//!
//! Flying
//! {2}{B}, Sacrifice a Food: Target creature gets -3/-3 until end of turn.
// End of the generated card header.
// Provisional (unread e8c3dff5faa1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BogNaughty
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{B}"),
        &[CostPart::sacrifice(Filter::Subtype(Subtype::Food))],
    ))
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[Modification::ModifyPt(-3, -3)],
        Duration::EndOfTurn,
    ))])
    .card();
