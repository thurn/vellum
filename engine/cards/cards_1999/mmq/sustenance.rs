// Generated from the card store by `just card header`: notes go below the end marker.
//! Sustenance {1}{G}
//! Enchantment
//!
//! {1}, Sacrifice a land: Target creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 83c8998940ae: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sustenance
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice(Filter::Types(Types::LAND))],
    ))
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
