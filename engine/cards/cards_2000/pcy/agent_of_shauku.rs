// Generated from the card store by `just card header`: notes go below the end marker.
//! Agent of Shauku {1}{B}
//! Creature — Human Mercenary, 1/1
//!
//! {1}{B}, Sacrifice a land: Target creature gets +2/+0 until end of turn.
// End of the generated card header.
// Phase draft 9b6f00a07184: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgentOfShauku
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{B}"),
        &[CostPart::sacrifice(Filter::Types(Types::LAND))],
    ))
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
