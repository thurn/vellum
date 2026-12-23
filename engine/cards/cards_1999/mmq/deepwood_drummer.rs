// Generated from the card store by `just card header`: notes go below the end marker.
//! Deepwood Drummer {1}{G}
//! Creature — Human Spellshaper, 1/1
//!
//! {G}, {T}, Discard a card: Target creature gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft 84d778e117f7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeepwoodDrummer
    .abilities(&[Ability::activated(Cost::of(
        mana("{G}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
