// Generated from the card store by `just card header`: notes go below the end marker.
//! Plagued Rusalka {B}
//! Creature — Spirit, 1/1
//!
//! {B}, Sacrifice a creature: Target creature gets -1/-1 until end of turn.
// End of the generated card header.
// Phase draft cec2edb27339: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlaguedRusalka
    .abilities(&[Ability::activated(Cost::of(
        mana("{B}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[Modification::ModifyPt(-1, -1)],
        Duration::EndOfTurn,
    ))])
    .card();
