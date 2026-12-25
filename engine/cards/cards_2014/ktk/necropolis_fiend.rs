// Generated from the card store by `just card header`: notes go below the end marker.
//! Necropolis Fiend {7}{B}{B}
//! Creature — Demon, 4/5
//!
//! Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
//! Flying
//! {X}, {T}, Exile X cards from your graveyard: Target creature gets -X/-X until end of turn.
// End of the generated card header.
// Provisional (unread 875a3c5d22f5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NecropolisFiend
    .keywords(Keywords::DELVE.union(Keywords::FLYING))
    .abilities(&[Ability::activated(Cost::of(
        mana("{X}"),
        &[CostPart::TAP, CostPart::exile_x_from_graveyard(Filter::Any)],
    ))
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[Modification::minus_pt_by(&Amount::X, &Amount::X)],
        Duration::EndOfTurn,
    ))])
    .card();
